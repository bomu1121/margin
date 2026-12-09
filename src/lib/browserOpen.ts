export const PLUGIN_BROWSER_OPEN_EVENT = 'yb-plugin-open-browser'

const MAX_URL_CHARS = 2048

export interface PluginBrowserOpenDetail {
  url: string
  fixed?: boolean
  title?: string
}

/** Plugins may only ask the host to navigate the rail browser to a public
 * http/https address. Credentials are rejected so a plugin cannot smuggle a
 * login into a URL that the user may later copy or bookmark. */
export function normalizePluginBrowserUrl(value: unknown): string {
  if (typeof value !== 'string') throw new Error('browser.open 需要 url')
  const trimmed = value.trim()
  if (!trimmed) throw new Error('链接为空')
  if (trimmed.length > MAX_URL_CHARS) {
    throw new Error(`链接不能超过 ${MAX_URL_CHARS} 个字符`)
  }
  let parsed: URL
  try {
    parsed = new URL(trimmed)
  } catch {
    throw new Error('链接格式无效')
  }
  if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') {
    throw new Error('只支持 http/https 链接')
  }
  if (parsed.username || parsed.password) {
    throw new Error('链接不能包含用户名或密码')
  }
  if (!parsed.hostname) throw new Error('链接缺少主机名')
  return parsed.toString()
}

/** Ask the note page to show the URL in its existing rail browser. A handled
 * request calls preventDefault(); an unhandled one means no note view is
 * mounted, so the plugin gets a clear error instead of a silent no-op. */
export function requestPluginBrowserOpen(value: unknown, fixed = false, title = ''): string {
  const url = normalizePluginBrowserUrl(value)
  const event = new CustomEvent<PluginBrowserOpenDetail>(PLUGIN_BROWSER_OPEN_EVENT, {
    detail: { url, fixed, title: title.trim().slice(0, 200) },
    cancelable: true,
  })
  if (!window.dispatchEvent(event)) return url
  throw new Error('当前页面没有可用的页边浏览')
}
