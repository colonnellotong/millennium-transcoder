const assert = require("node:assert/strict");
const fs = require("node:fs/promises");
const path = require("node:path");
const { setTimeout: delay } = require("node:timers/promises");
const { _electron: electron } = require("playwright");

const projectDirectory = path.resolve(__dirname, "..");

async function waitForWindowState(app, expected) {
  const deadline = Date.now() + 10000;
  let state;
  do {
    state = await app.evaluate(({ BrowserWindow }) => {
      const current = BrowserWindow.getAllWindows()[0];
      return {
        minimized: current.isMinimized(),
        maximized: current.isMaximized()
      };
    });
    if (Object.entries(expected).every(([key, value]) => state[key] === value)) return;
    await delay(50);
  } while (Date.now() < deadline);
  assert.fail(`Window state ${JSON.stringify(state)} did not reach ${JSON.stringify(expected)}`);
}

async function main() {
  const packagedExecutable = process.env.APP_EXECUTABLE;
  const app = await electron.launch({
    executablePath: packagedExecutable
      ? path.resolve(projectDirectory, packagedExecutable)
      : require("electron"),
    args: packagedExecutable ? [] : ["."],
    cwd: projectDirectory,
    timeout: 30000
  });
  let closed = false;
  let page;
  const errors = [];
  const diagnostics = new Set();
  app.context().on("console", message => {
    if (message.type() === "error" || message.type() === "warning") {
      diagnostics.add(`[renderer ${message.type()}] ${message.text()}`);
    }
  });
  app.context().on("weberror", event => {
    errors.push(event.error().message);
    diagnostics.add(`[renderer exception] ${event.error().message}`);
  });
  try {
    page = await app.firstWindow();
    await page.waitForSelector("html.desktop #source");
    const source = page.locator("#source");
    const result = page.locator("#result");
    const setInput = async (input, expected) => {
      await source.fill(input);
      await page.waitForFunction(
        expectedText => document.querySelector("#result").value === expectedText,
        expected,
        { timeout: 5000 }
      );
    };

    const bounds = await page.locator("#window").boundingBox();
    assert.deepEqual(bounds, { x: 0, y: 0, width: 355, height: 666 });
    const inputBounds = await source.boundingBox();
    const outputBounds = await result.boundingBox();
    assert.equal(inputBounds.width, 322);
    assert.equal(inputBounds.height, 241);
    assert.equal(outputBounds.width, inputBounds.width);
    assert.equal(outputBounds.height, inputBounds.height);
    assert.equal(await page.evaluate(() => typeof require), "undefined");
    assert.equal(await page.locator("#open-tables").textContent(), "码表: 3755 字");
    await fs.mkdir(path.join(projectDirectory, "dist"), { recursive: true });
    await page.screenshot({ path: path.join(projectDirectory, "dist/ui-preview.png") });

    await setInput("我这里搞定了", "鎴戣繖閲屾悶瀹氫簡");
    await setInput("鎴戣繖閲屾悶瀹氫簡", "我这里搞定了");
    // 第 13 期 07:50、08:10、11:10、13:50 的画面样例。
    await setInput("不知道", "涓嶇煡閬�");
    await setInput("她不是14号就不见了吗", "濂逛笉鏄�14鍙峰氨涓嶈�佷簡鍚�");
    await setInput("对不起对不起", "瀵逛笉璧峰�逛笉璧�");
    await setInput("润康！！你还活着！！", "娑﹀悍锛侊紒浣犺繕娲荤潃锛侊紒");
    await setInput("娑﹀悍锛侊紒浣犺繕娲荤潃锛侊紒", "润康！！你还活着！！");
    await setInput("你为啥不回我消息", "浣犱负鍟ヤ笉鍥炴垜娑堟伅");
    await setInput("浣犱负鍟ヤ笉鍥炴垜娑堟伅", "你为啥不回我消息");
    await setInput("涓嶇煡閬�", "［该行含替换符 �，无法唯一还原原文。］");
    await setInput("你好", "浣犲ソ");
    await setInput("浣犲ソ", "你好");
    await setInput("你好\n\n梁嘉豪 14:31:00\nABC", "浣犲ソ\n\n梁嘉豪 14:31:00\nABC");
    await setInput("", "");

    // Read an actual GBK file and a UTF-8 BOM file through the import controls.
    await page.locator("#open-tables").click();
    await page.locator("#plain-file").setInputFiles({
      name: "常用字.txt",
      mimeType: "text/plain",
      buffer: Buffer.from([0xc4, 0xe3, 0x20, 0xba, 0xc3])
    });
    await page.locator("#coded-file").setInputFiles({
      name: "a.txt",
      mimeType: "text/plain",
      buffer: Buffer.from("\ufeff丂\r\n丄", "utf8")
    });
    await page.locator("#import").click();
    await page.waitForFunction(() => !document.querySelector("#tables").open);
    assert.equal(await page.locator("#open-tables").textContent(), "码表: 2 字");
    await setInput("你好\n丂丄", "丂丄\n你好");

    await page.locator("#open-tables").click();
    await page.locator("#plain-file").setInputFiles({
      name: "常用字.txt",
      mimeType: "text/plain",
      buffer: Buffer.from("你 好", "utf8")
    });
    await page.locator("#coded-file").setInputFiles({
      name: "a.txt",
      mimeType: "text/plain",
      buffer: Buffer.from("甲", "utf8")
    });
    await page.locator("#import").click();
    await page.locator("#error").waitFor({ state: "visible" });
    assert.equal(await page.locator("#error").textContent(), "两张码表须有相同的字数，且不能为空。");
    await page.locator("#cancel").click();
    await setInput("你好", "丂丄");
    assert.equal(await page.locator("#open-tables").textContent(), "码表: 2 字");

    await page.locator("#minimize").click();
    await waitForWindowState(app, { minimized: true });
    await app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0].restore());
    await waitForWindowState(app, { minimized: false });
    assert.equal(await source.isVisible(), true);
    assert.equal(await source.inputValue(), "你好");

    await page.locator("#maximize").click();
    await waitForWindowState(app, { maximized: true });
    await page.waitForFunction(() => document.querySelector("#maximize").title === "还原");
    await page.locator("#maximize").click();
    await waitForWindowState(app, { maximized: false });
    await page.waitForFunction(() => document.querySelector("#maximize").title === "最大化");
    await page.waitForFunction(() => {
      const restored = document.querySelector("#window").getBoundingClientRect();
      return restored.width === 355 && restored.height === 666;
    });
    assert.deepEqual(await page.locator("#window").boundingBox(), bounds);
    assert.deepEqual(errors, []);

    await Promise.all([
      app.waitForEvent("close", { timeout: 10000 }),
      page.locator("#close-window").click()
    ]);
    closed = true;
    console.log("PASS: desktop layout, conversion, GBK/UTF-8 import, failed import preservation, native window controls, clean shutdown.");
  } catch (error) {
    // Include messages emitted before firstWindow() returned, such as a CSP failure.
    if (page && !page.isClosed()) {
      for (const message of await page.consoleMessages()) {
        if (message.type() === "error" || message.type() === "warning") {
          diagnostics.add(`[renderer ${message.type()}] ${message.text()}`);
        }
      }
      for (const failure of await page.pageErrors()) {
        diagnostics.add(`[renderer exception] ${failure.message}`);
      }
    }
    for (const message of diagnostics) console.error(message);
    throw error;
  } finally {
    if (!closed) await app.close();
  }
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
