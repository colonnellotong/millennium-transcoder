# 千禧转码器

根据《千禧网络怪谈》第 13 期的截图制作，提供 XP 风格 Windows、Mac 桌面版和独立的单文件离线网页版。

1.1.0 桌面版使用 Rust 实现转换逻辑，使用 egui/eframe 原生绘制窗口和控件，不依赖 Electron、HTML、浏览器或 WebView2。内嵌 GNU Unifont 18.0.02 的 16px 点阵字体，近似截图中的宋体风格，无需安装字体；它不是已确认的视频原字库。

## 下载与运行

| 平台 | 下载 | 运行方式 |
| --- | --- | --- |
| Windows 10 / 11（64 位） | [安装版 EXE（3.0 MB）](https://github.com/colonnellotong/millennium-transcoder/releases/download/v1.1.0/MillenniumTranscoder-1.1.0-x64-setup.exe) · [便携版 EXE（11.1 MB）](https://github.com/colonnellotong/millennium-transcoder/releases/download/v1.1.0/MillenniumTranscoder-1.1.0-x64-portable.exe) | 安装版可创建快捷方式，便携版双击即用 |
| macOS 13+（Apple Silicon 与 Intel 通用） | [安装镜像 DMG（9.3 MB）](https://github.com/colonnellotong/millennium-transcoder/releases/download/v1.1.0/MillenniumTranscoder-1.1.0-mac-universal.dmg) · [应用 ZIP（8.0 MB）](https://github.com/colonnellotong/millennium-transcoder/releases/download/v1.1.0/MillenniumTranscoder-1.1.0-mac-universal.zip) | 打开 DMG 后将应用拖入「应用程序」，或解压 ZIP 后打开应用 |
| 离线网页版 | [单文件 HTML（102 KB）](https://github.com/colonnellotong/millennium-transcoder/releases/download/v1.1.0/transcoder.html) | 下载后用浏览器打开，无需安装，可离线使用 |

安装后的 Mac 通用应用约 21.6 MB。源码压缩包和 SHA-256 校验文件见 [v1.1.0 发布页](https://github.com/colonnellotong/millennium-transcoder/releases/tag/v1.1.0)。[查看 1.1.0 更新日志](RELEASE_NOTES.md)

Windows 版支持 Windows 10 / 11 x64，使用 OpenGL 绘制，需要可用的显卡驱动。外观采用 XP 风格，运行环境要求为现代 Windows。发行程序尚未签名，Windows 可能提示未知发布者。

Mac 版要求 macOS 13 或更高版本，通用包同时包含 Apple Silicon 与 Intel 架构，支持 Command 复制、粘贴等编辑快捷键。当前 Mac 构建使用本地 ad-hoc 签名，未经过 Apple 公证。

## 使用

在「打字」框直接输入文字或粘贴乱码，结果在 300 毫秒内更新。正常文字默认把 UTF-8 字节按 GBK 解读；可反解的乱码自动还原，无需切换模式。使用内嵌的 Python GBK 映射，保持对非法字节的处理一致。

整行无法反解时，会按空格、常见标点和表情等明确边界尝试分段，保留正常标签。支持 Windows 换行的聊天记录，昵称和时间戳行原样保留。没有分隔符的正常中文与乱码混排仍可能存在方向歧义。

本次运行会在内存中保留最多 256 条有信息损失的转换记录。由程序生成的乱码再贴回上框时，可以根据已知原文完整还原；同一串乱码对应多个原文时不作猜测，仍显示［缺字］。记录不写入磁盘，刷新网页或退出程序后清空。因此首次粘贴的外部乱码不一定能补齐。

右上角按钮从左到右为最小化、最大化／还原、关闭。鼠标悬停时按钮变深，按下时进一步加深。桌面版直接控制系统窗口，关闭后退出程序。

网页版最小化后可点左下角按钮恢复，最大化会铺满浏览器内容区，再点可还原。关闭按钮会尝试关闭当前标签；浏览器不允许时收起页面中的窗口，并提供重新打开入口。网页无法最小化整个浏览器。

已对照用户提供的第 13 期本地视频，核查了 05:24 的首次转换和后续聊天示例。

```text
我这里搞定了
鎴戣繖閲屾悶瀹氫簡
```

07:50 的「不知道」输出「涓嶇煡閬�」。08:10 的「她不是14号就不见了吗」、11:10 的「对不起对不起」也会产生替换符。13:50 的「润康！！你还活着！！」「你为啥不回我消息」可以完整往返转换。这些样例已纳入桌面检查。

完整原码表尚未取得。视频 04:20 使用按拼音排列的 3755 个一级汉字建立文件，04:36 要求另一端复制后保存为 a.txt 回传。底栏的「3755 字」按参考界面保留，当前默认转换使用编码规则。

奇数字节或非法 GBK 字节使用 � 替代。反向转换时尽量保留仍能确定的文字，无法确定的部分显示［缺字］；一个标记可能代表一个或多个字。视频 07:10 有一段包含此符号的输入被完整还原，但丢失的字节无法仅凭替换符唯一确定。例如「对」「寡」「寿」都能产生相同的「瀵�」。本程序不猜词，也不把预存的视频答案当成通用解码。

视频画面里的源码通过 `zheng[a] = b`、`fan[b] = a` 建立正向和反向字典，再按每行首字选择转换方向。完整对应表尚未取得，且这段逐字字典源码不能完整解释视频里部分跨字符编码、长度变化和缺失字符恢复的行为。

点击底部「码表」栏导入常用字.txt 和 a.txt。每个文件用空格或换行分隔单字，两张字表按位置配对，字数必须一致，各自不能有重复字符。支持 GBK 与 UTF-8，导入的码表在本次运行中有效。

导入后按截图中的字典规则逐字转换，每行首字出现在反向码表时解码，否则编码。缺失字符替换为 □。若正反表的字符集合重叠，方向判断可能有歧义。界面按截图重绘，系统显示缩放仍会影响最终像素效果。

## 本地开发

需要 Node.js 24、Rust 1.95 或更高版本。Windows 构建还需要 Visual Studio C++ Build Tools、Windows SDK 和 NSIS；Mac 构建需要 Xcode Command Line Tools。

```sh
npm ci
npm start
npm test
```

`npm start` 运行 native/Cargo.toml 对应的原生桌面程序。`npm test` 检查独立网页版的转换逻辑，并执行 Rust 核心测试；它不代替桌面窗口、中文输入法和文件选择框的实际检查。

在 Windows 上构建便携版和安装版，确保 makensis 在 PATH 中：

```sh
npm run build:win
```

在 Mac 上先安装两个 Rust 架构目标，再构建通用 DMG 和 ZIP：

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run build:mac
```

打包脚本在 desktop/build-rust.cjs，本地桌面产物位于 dist/rust。Mac 构建将两个架构合并为通用应用，进行本地 ad-hoc 签名，再生成 DMG 和 ZIP。Windows 跨平台构建使用 cargo-xwin，还需要 LLVM 和 NSIS；在 Mac 上运行 Windows 构建不代表已在 Windows 实测。

GitHub Actions 在 main 更新或手动运行时执行转换测试并构建 Windows 版，产物名为 millennium-transcoder-windows-x64；推送 v 开头的标签会发布 Release。CI 不进行桌面 GUI 测试。本地构建不触发这些上传流程。

native 是桌面版源码；web/转码器.html 是独立的离线网页版，保留 JavaScript 转换实现，可直接用浏览器打开。

## 字体与图标来源

桌面版字体来自 [GNU Unifont 官方](https://unifoundry.com/unifont/index.html)，使用未修改的 18.0.02 OTF 文件。已逐项核对 GBK 的 21,791 个字符映射，全部有对应字形。字体按 SIL Open Font License 1.1 内嵌分发，版权声明与完整许可随程序提供；字体的许可不改变应用的许可。独立网页版仍使用系统字体。

红色 Tk 图标来自 Tcl/Tk 官方历史版本 core-8-4-16 的 [win/rc/tk.ico](https://github.com/tcltk/tk/blob/core-8-4-16/win/rc/tk.ico)，Tk 8.5.0 中也包含相同资源。[tk_base.rc](https://github.com/tcltk/tk/blob/core-8-4-16/win/rc/tk_base.rc) 将它注册为默认窗口图标。

标题栏和网页标签使用原始红色 16×16 帧，Windows 程序图标按该帧生成多个尺寸，Mac 的 ICNS 使用相同图标帧转换。原文件和许可保存在 assets 目录，许可同时内嵌于离线 HTML。
