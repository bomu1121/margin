// Warm the small Latin faces used by the shell and reading views so they are
// already resolved before route content paints. The CJK faces are ~1.5 MB each
// and stay on the browser's on-demand loading path.
const CORE_FONTS = [
  '400 16px "Sora"',
  '500 16px "Sora"',
  '400 16px "Inter"',
  '400 16px "Newsreader"',
  '400 16px "Bricolage Grotesque"',
  '500 16px "Bricolage Grotesque"',
  '400 16px "JetBrains Mono"',
]

let started = false

export function warmCoreFonts(): void {
  if (started || typeof document === 'undefined' || !document.fonts?.load) return
  started = true
  for (const font of CORE_FONTS) {
    void document.fonts.load(font).catch(() => undefined)
  }
}
