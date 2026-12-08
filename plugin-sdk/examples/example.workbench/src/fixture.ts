export interface ReadingItem {
  id: string
  title: string
  done: boolean
}

export const defaultItems: ReadingItem[] = [
  { id: 'example-1', title: '阅读 docs/PLUGIN_SDK.md 的消息协议', done: true },
  { id: 'example-2', title: '把面板挂到 plugin.json 的 panels[0]', done: true },
  { id: 'example-3', title: '用 devPaneUrl 打开 HMR 开发循环', done: false },
]
