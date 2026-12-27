import bricolage400Url from '../assets/fonts/bricolage-400.woff2?url'
import bricolage500Url from '../assets/fonts/bricolage-500.woff2?url'
import newsreader400Url from '../assets/fonts/newsreader-400.woff2?url'
import notoSerif400Url from '../assets/fonts/noto-serif-sc-400.woff2?url'
import notoSerif600Url from '../assets/fonts/noto-serif-sc-600.woff2?url'
import sora400Url from '../assets/fonts/sora-400.woff2?url'
import sora500Url from '../assets/fonts/sora-500.woff2?url'

/**
 * R7 whole-note reading layout hosting.
 *
 * Rust renders a complete, offline HTML document (inline CSS, no scripts, no
 * network). The app only injects the host environment: CSP, bundled fonts and
 * the current theme. Markdown remains the annotation/search surface; this
 * view is a reading lens that can be switched back at any time.
 */

const FONT_FACES: Array<[string, number, string]> = [
  ['Sora', 400, sora400Url],
  ['Sora', 500, sora500Url],
  ['Newsreader', 400, newsreader400Url],
  ['Bricolage Grotesque', 400, bricolage400Url],
  ['Bricolage Grotesque', 500, bricolage500Url],
  ['Noto Serif SC', 400, notoSerif400Url],
  ['Noto Serif SC', 600, notoSerif600Url],
]

function fontFaceCss(): string {
  return FONT_FACES.map(
    ([family, weight, url]) =>
      `@font-face{font-family:"${family}";font-style:normal;font-weight:${weight};font-display:swap;src:url("${new URL(url, window.location.href).href}") format("woff2")}`,
  ).join('')
}

const LAYOUT_CSP =
  "default-src 'none'; style-src 'unsafe-inline'; img-src data: https: http:; " +
  "font-src 'self' data:; script-src 'none'; connect-src 'none'; " +
  "form-action 'none'; base-uri 'none'"

function headInjection(): string {
  return `<meta http-equiv="Content-Security-Policy" content="${LAYOUT_CSP}"><style>${fontFaceCss()}</style>`
}

export function buildLayoutNoteDoc(raw: string): string {
  const html = raw.trim()
  if (!html) return ''
  // The renderer never emits scripts; refuse anything that tries.
  if (/<script\b/i.test(html)) return ''
  const injection = headInjection()
  if (/<head\b[^>]*>/i.test(html)) {
    return html.replace(/<head\b[^>]*>/i, (open) => `${open}${injection}`)
  }
  if (/<html\b[^>]*>/i.test(html)) {
    return html.replace(/<html\b[^>]*>/i, (open) => `${open}<head>${injection}</head>`)
  }
  return `<head>${injection}</head>${html}`
}

export function applyLayoutFrameTheme(frame: HTMLIFrameElement | null | undefined): void {
  const root = frame?.contentDocument?.documentElement
  if (!root) return
  const host = document.documentElement
  const theme = host.dataset.theme || 'neutral'
  const mode = host.dataset.mode || 'light'
  root.dataset.theme = theme
  root.dataset.mode = mode
  root.style.colorScheme = mode
}
