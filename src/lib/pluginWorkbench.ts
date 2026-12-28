import type { PluginInfo } from '../types'

export interface PluginWorkbenchRoute {
  pluginId: string
  routeName: string
  path: string
  navLabel: string
  actionLabel: string
}

export const PLUGIN_WORKBENCH_ROUTES: readonly PluginWorkbenchRoute[] = [
  {
    pluginId: 'gitpane.workbench',
    routeName: 'gitpane',
    path: '/gitpane',
    navLabel: 'GitPane',
    actionLabel: '打开 GitPane',
  },
  {
    pluginId: 'weekpane.workbench',
    routeName: 'weekpane',
    path: '/weekpane',
    navLabel: 'WeekPane',
    actionLabel: '打开 WeekPane',
  },
  {
    pluginId: 'groupferry.pane',
    routeName: 'groupferry',
    path: '/groupferry',
    navLabel: '群渡',
    actionLabel: '打开群渡',
  },
  {
    pluginId: 'resourcepane.workbench',
    routeName: 'metrics',
    path: '/metrics',
    navLabel: '资源',
    actionLabel: '打开资源监控',
  },
  {
    pluginId: 'commonpages.workbench',
    routeName: 'common',
    path: '/common',
    navLabel: '常用',
    actionLabel: '打开常用页',
  },
  {
    pluginId: 'packrunner.workbench',
    routeName: 'pack',
    path: '/pack',
    navLabel: '打包',
    actionLabel: '打开打包台',
  },
  {
    pluginId: 'biliwatch.workbench',
    routeName: 'watch',
    path: '/watch',
    navLabel: '待看',
    actionLabel: '打开待看',
  },
]

export function pluginWorkbenchForId(pluginId: string): PluginWorkbenchRoute | null {
  return PLUGIN_WORKBENCH_ROUTES.find((entry) => entry.pluginId === pluginId) ?? null
}

export function pluginWorkbenchForRouteName(routeName: string): PluginWorkbenchRoute | null {
  return PLUGIN_WORKBENCH_ROUTES.find((entry) => entry.routeName === routeName) ?? null
}

export function pluginCanOpenWorkbench(plugin: PluginInfo | null | undefined): boolean {
  return Boolean(plugin && plugin.enabled && !plugin.error)
}
