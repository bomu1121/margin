import type { NoteMeta } from '../types'

/**
 * A note tagged `格式/HTML` is a full-page HTML document, not Markdown.
 *
 * The body is hosted in a sandboxed, opaque-origin iframe. It may run its own
 * inline scripts (charts, diagrams), but it gets no network, no Tauri IPC and
 * no access to the host DOM. Markdown features (annotations, outline, chat
 * retrieval) are deliberately skipped for these notes.
 */
const HTML_NOTE_TAGS = new Set(['格式/html', 'html-note', 'html笔记'])

const THEME_VARS = [
  '--paper',
  '--surface',
  '--rail',
  '--ink',
  '--ink-2',
  '--ink-3',
  '--line',
  '--line-2',
  '--blue',
  '--blue-soft',
  '--blue-line',
  '--gold',
  '--gold-soft',
  '--gold-line',
  '--green',
  '--red',
  '--sans',
  '--serif',
  '--mono',
]

const CSP =
  "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; " +
  "img-src data:; font-src data:; media-src data:; connect-src 'none'; " +
  "form-action 'none'; base-uri 'none'"

const BRIDGE = `<script>(function(){window.addEventListener('message',function(event){var data=event.data;if(!data||data.type!=='yebian-html-note-theme'||!data.vars)return;var root=document.documentElement;for(var key in data.vars){if(Object.prototype.hasOwnProperty.call(data.vars,key)){root.style.setProperty(key,data.vars[key]);}}});})();</script>`

const BASE_CSS = `
*,*::before,*::after{box-sizing:border-box}
html,body{margin:0;padding:0;background:var(--paper);color:var(--ink);font-family:var(--sans);font-size:14px;line-height:1.65}
body{padding:24px}
h1{font-size:18px;font-weight:500;line-height:1.25;margin:0}
h2{font-size:16px;font-weight:500;line-height:1.3;margin:0}
.text-small{font-size:12px}
.cursor-interaction{cursor:pointer}
code{font-family:var(--mono)}
img,svg{max-width:100%}
:root{
  --background:var(--paper);
  --foreground:var(--ink);
  --card:var(--surface);
  --card-foreground:var(--ink);
  --popover:var(--surface);
  --popover-foreground:var(--ink);
  --primary:var(--blue);
  --primary-foreground:var(--paper);
  --secondary:var(--rail);
  --secondary-foreground:var(--ink);
  --muted:var(--rail);
  --muted-foreground:var(--ink-3);
  --accent:var(--blue-soft);
  --accent-foreground:var(--ink);
  --destructive:var(--red);
  --border:var(--line);
  --input:var(--line);
  --ring:var(--blue);
  --orange:var(--gold);
  --font-size-base:14px;
  --viz-series-1:var(--blue);
  --viz-series-2:var(--green);
  --viz-series-3:var(--gold);
  --viz-series-4:var(--red);
  --viz-series-5:var(--ink-3);
  --viz-series-6:var(--ink-2);
}`

function readThemeVars(): Record<string, string> {
  const styles = getComputedStyle(document.documentElement)
  const vars: Record<string, string> = {}
  for (const name of THEME_VARS) vars[name] = styles.getPropertyValue(name).trim()
  return vars
}

function themeBlock(vars: Record<string, string>): string {
  return `:root{${Object.entries(vars)
    .map(([name, value]) => `${name}:${value}`)
    .join(';')}}`
}

export function isHtmlNote(meta: NoteMeta | null | undefined): boolean {
  if (!meta) return false
  return meta.tags.some((tag) => HTML_NOTE_TAGS.has(tag.trim().toLowerCase()))
}

function injectFullDocument(body: string, theme: string): string {
  const meta = `<meta http-equiv="Content-Security-Policy" content="${CSP}">`
  const style = `<style>${theme}</style>`
  let out = body
  if (/<head[^>]*>/i.test(out)) {
    out = out.replace(/<head([^>]*)>/i, `<head$1>${meta}${style}`)
  } else if (/<html[^>]*>/i.test(out)) {
    out = out.replace(/<html([^>]*)>/i, `<html$1><head>${meta}${style}</head>`)
  } else {
    out = `<!doctype html><html><head>${meta}${style}</head><body>${out}`
  }
  if (/<\/body>/i.test(out)) {
    out = out.replace(/<\/body>/i, `${BRIDGE}</body>`)
  } else {
    out += BRIDGE
  }
  if (!/<\/html>/i.test(out)) out += '</html>'
  return out
}

export function buildHtmlNoteDoc(body: string): string {
  const raw = body.trim()
  const theme = themeBlock(readThemeVars())
  if (!raw) {
    return `<!doctype html><html><head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="${CSP}"><style>${theme}${BASE_CSS}</style></head><body><p class="text-small" style="color:var(--ink-3)">这篇 HTML 笔记还没有内容。</p></body></html>`
  }
  if (/<!doctype|<html[\s>]/i.test(raw)) return injectFullDocument(raw, theme)
  return `<!doctype html><html><head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="${CSP}"><style>${theme}${BASE_CSS}</style></head><body>${raw}${BRIDGE}</body></html>`
}

export function postHtmlNoteTheme(frame: HTMLIFrameElement | null): void {
  if (!frame?.contentWindow) return
  try {
    frame.contentWindow.postMessage(
      { type: 'yebian-html-note-theme', vars: readThemeVars() },
      '*',
    )
  } catch {
    // A reloaded/failed frame cannot take the update; its next load gets the
    // current theme from the generated srcdoc.
  }
}
