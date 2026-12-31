// What the page of `pinax web` may ask of the computer in the app, and all of it: a path the person chooses in the system's own
// window, or none (D-102). It says what the file is called there, which Pinax declares.
const { contextBridge, ipcRenderer } = require('electron')

contextBridge.exposeInMainWorld('pinaxApp', {
  folder: () => ipcRenderer.invoke('folder'),
  file: (name) => ipcRenderer.invoke('file', name),
})
