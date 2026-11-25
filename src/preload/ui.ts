// Preload for the browser's own UI view. Exposes a narrow, typed bridge.
import { contextBridge, ipcRenderer } from 'electron'
import { IPC, type UiBridge } from '../shared/types'

const bridge: UiBridge = {
  onState: (cb) => {
    ipcRenderer.on(IPC.state, (_e, state) => cb(state))
  },
  ready: () => ipcRenderer.send(IPC.ready),
  height: (px) => ipcRenderer.send(IPC.height, px),
  close: () => ipcRenderer.send(IPC.close),
  suggest: (mode, query) => ipcRenderer.invoke(IPC.suggest, mode, query),
  submit: (payload) => ipcRenderer.send(IPC.submit, payload),
  find: (query) => ipcRenderer.send(IPC.find, query),
  selectTab: (id) => ipcRenderer.send(IPC.selectTab, id),
  closeTab: (id) => ipcRenderer.send(IPC.closeTab, id),
  selectSpace: (n) => ipcRenderer.send(IPC.selectSpace, n),
}

contextBridge.exposeInMainWorld('nb', bridge)
