const { app, BrowserWindow, ipcMain, Menu, session } = require("electron");
const path = require("node:path");
const { pathToFileURL } = require("node:url");
const { createHash } = require("node:crypto");
const { readFileSync } = require("node:fs");

const pagePath = path.join(__dirname, "../web/转码器.html");
const pageURL = pathToFileURL(pagePath).href;
const page = readFileSync(pagePath, "utf8");
const script = page.match(/<script>([\s\S]*?)<\/script>/)[1].replace(/\r\n?/g, "\n");
const scriptHash = createHash("sha256").update(script).digest("base64");
let window;

function createWindow() {
  window = new BrowserWindow({
    width: 355,
    height: 666,
    minWidth: 320,
    minHeight: 480,
    useContentSize: true,
    frame: false,
    show: false,
    backgroundColor: "#ece9d8",
    title: "转码器",
    icon: path.join(__dirname, "../assets/app.ico"),
    autoHideMenuBar: true,
    webPreferences: {
      preload: path.join(__dirname, "preload.cjs"),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true
    }
  });
  window.webContents.setWindowOpenHandler(() => ({ action: "deny" }));
  window.webContents.on("will-navigate", event => event.preventDefault());
  const sendWindowState = () => {
    window.webContents.send("window-state", { maximized: window.isMaximized() });
  };
  window.on("maximize", sendWindowState);
  window.on("unmaximize", sendWindowState);
  window.webContents.on("did-finish-load", sendWindowState);
  window.once("ready-to-show", () => window.show());
  window.on("closed", () => { window = null; });
  window.loadFile(pagePath);
}

ipcMain.on("window-action", (event, action) => {
  if (!window || event.sender !== window.webContents ||
      event.senderFrame !== window.webContents.mainFrame ||
      event.senderFrame.url !== pageURL) return;
  switch (action) {
    case "minimize":
      window.minimize();
      break;
    case "maximize":
      if (window.isMaximized()) window.unmaximize();
      else window.maximize();
      break;
    case "close":
      window.close();
      break;
  }
});

app.whenReady().then(() => {
  Menu.setApplicationMenu(null);
  session.defaultSession.setPermissionRequestHandler((contents, permission, callback) => callback(false));
  session.defaultSession.setPermissionCheckHandler(() => false);
  session.defaultSession.webRequest.onHeadersReceived((details, callback) => {
    callback({
      responseHeaders: {
        ...details.responseHeaders,
        "Content-Security-Policy": [
          `default-src 'none'; script-src 'sha256-${scriptHash}'; style-src 'unsafe-inline'; img-src data:; form-action 'none'; base-uri 'none'`
        ]
      }
    });
  });
  createWindow();
  app.on("activate", () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on("window-all-closed", () => app.quit());
