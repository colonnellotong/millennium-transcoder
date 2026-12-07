const { contextBridge, ipcRenderer } = require("electron");

contextBridge.exposeInMainWorld("desktop", {
  minimize: () => ipcRenderer.send("window-action", "minimize"),
  toggleMaximize: () => ipcRenderer.send("window-action", "maximize"),
  close: () => ipcRenderer.send("window-action", "close"),
  onWindowState: callback => {
    ipcRenderer.on("window-state", (event, state) => callback(state));
  }
});
