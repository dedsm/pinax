// What the page of `pinax web` may ask of the computer in the app, and all of it: a path the person chooses in the system's own
// window, or none (D-102). It says what the file is called there, which Pinax declares. Once a newer Pinax is in place it asks the
// app to start again (D-108).
const { contextBridge, ipcRenderer } = require('electron')

contextBridge.exposeInMainWorld('pinaxApp', {
  folder: () => ipcRenderer.invoke('folder'),
  file: (name) => ipcRenderer.invoke('file', name),
  startsAgain: (isHidden) => ipcRenderer.invoke('starts again', isHidden === true),
})
