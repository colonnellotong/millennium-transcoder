const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const root = path.resolve(__dirname, '..');
const version = require('../package.json').version;
const environment = { ...process.env };
// Windows commonly exposes "Path"; a spread env object is case-sensitive.
const pathKey = Object.keys(environment).find(key => key.toLowerCase() === 'path') || 'PATH';
environment[pathKey] = path.join(os.homedir(), '.cargo', 'bin') + path.delimiter + (environment[pathKey] || '');
const output = path.join(root, 'dist/rust');
const target = path.join(root, 'native/target');
fs.mkdirSync(output, { recursive: true });
function run(command, args) {
  const result = spawnSync(command, args, { cwd: root, env: environment, stdio: 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}
const cargoArgs = ['build', '--release', '--locked', '--manifest-path', 'native/Cargo.toml'];
if (process.argv[2] === 'mac') {
  if (process.platform !== 'darwin') throw new Error('Mac 打包需要在 macOS 上运行');
  environment.MACOSX_DEPLOYMENT_TARGET = '13.0';
  for (const arch of ['aarch64-apple-darwin', 'x86_64-apple-darwin']) run('cargo', [...cargoArgs, '--target', arch]);
  const stage = path.join(output, 'mac-universal');
  const app = path.join(stage, '千禧转码器.app');
  const contents = path.join(app, 'Contents');
  fs.mkdirSync(path.join(contents, 'MacOS'), { recursive: true });
  fs.mkdirSync(path.join(contents, 'Resources'), { recursive: true });
  run('lipo', ['-create', ...['aarch64-apple-darwin', 'x86_64-apple-darwin'].map(arch => path.join(target, arch, 'release/MillenniumTranscoder')), '-output', path.join(contents, 'MacOS/MillenniumTranscoder')]);
  fs.chmodSync(path.join(contents, 'MacOS/MillenniumTranscoder'), 0o755);
  fs.copyFileSync(path.join(root, 'assets/app.icns'), path.join(contents, 'Resources/app.icns'));
  fs.copyFileSync(path.join(root, 'assets/TK-LICENSE.txt'), path.join(contents, 'Resources/TK-LICENSE.txt'));
  for (const name of ['UNIFONT-LICENSE.txt']) {
    fs.copyFileSync(path.join(root, 'assets/fonts', name), path.join(contents, 'Resources', name));
  }
  fs.writeFileSync(path.join(contents, 'Info.plist'), `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>千禧转码器</string>
<key>CFBundleDisplayName</key><string>千禧转码器</string>
<key>CFBundleExecutable</key><string>MillenniumTranscoder</string>
<key>CFBundleIdentifier</key><string>io.github.colonnellotong.millennium-transcoder</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>${version}</string>
<key>CFBundleVersion</key><string>${version}</string>
<key>CFBundleIconFile</key><string>app.icns</string>
<key>LSMinimumSystemVersion</key><string>13.0</string>
<key>LSApplicationCategoryType</key><string>public.app-category.utilities</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>\n`);
  // Explicit ad-hoc signing: no identity lookup, certificate import or notarization.
  run('codesign', ['--force', '--sign', '-', '--timestamp=none', app]);
  run('codesign', ['--verify', '--deep', '--strict', app]);
  const applications = path.join(stage, 'Applications');
  if (!fs.existsSync(applications)) fs.symlinkSync('/Applications', applications);
  run('hdiutil', ['create', '-ov', '-format', 'UDZO', '-volname', '千禧转码器', '-srcfolder', stage, path.join(output, `MillenniumTranscoder-${version}-mac-universal.dmg`)]);
  run('ditto', ['-c', '-k', '--sequesterRsrc', '--keepParent', app, path.join(output, `MillenniumTranscoder-${version}-mac-universal.zip`)]);
} else if (process.argv[2] === 'win') {
  environment.CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static';
  environment.XWIN_ARCH = 'x86_64';
  run('cargo', [...(process.platform === 'win32' ? [] : ['xwin']), ...cargoArgs, '--target', 'x86_64-pc-windows-msvc']);
  const exe = path.join(target, 'x86_64-pc-windows-msvc/release/MillenniumTranscoder.exe');
  fs.copyFileSync(exe, path.join(output, `MillenniumTranscoder-${version}-x64-portable.exe`));
  const flag = process.platform === 'win32' ? '/' : '-';
  run('makensis', [
    `${flag}DVERSION=${version}`,
    `${flag}DAPP_EXE=${exe}`,
    `${flag}DAPP_ICON=${path.join(root, 'assets/app.ico')}`,
    `${flag}DTK_LICENSE=${path.join(root, 'assets/TK-LICENSE.txt')}`,
    `${flag}DUNIFONT_LICENSE=${path.join(root, 'assets/fonts/UNIFONT-LICENSE.txt')}`,
    `${flag}DOUTPUT_FILE=${path.join(output, `MillenniumTranscoder-${version}-x64-setup.exe`)}`,
    path.join(root, 'native/resources/installer.nsi'),
  ]);
} else throw new Error('用法：node desktop/build-rust.cjs mac|win');
console.log(`本地产物：${output}`);
