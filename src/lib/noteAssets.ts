import * as api from './api'

function decodedSource(raw: string): string {
  const withoutQuery = raw.split(/[?#]/, 1)[0] ?? ''
  try {
    return decodeURIComponent(withoutQuery)
  } catch {
    return withoutQuery
  }
}

function missingLabel(img: HTMLImageElement, raw: string): string {
  const alt = (img.alt || '').trim()
  if (alt) return `图片未加载：${alt}`
  const name = raw.replace(/\\/g, '/').split('/').pop() || '图片'
  return `图片未加载：${name}`
}

function markMissing(img: HTMLImageElement, raw: string): void {
  const label = missingLabel(img, raw)
  const figure = img.closest<HTMLElement>('.note-figure')
  const replacement = document.createElement(figure ? 'div' : 'span')
  replacement.className = 'note-image-missing'
  replacement.setAttribute('role', 'img')
  replacement.setAttribute('aria-label', label)
  replacement.textContent = label

  if (figure) {
    figure.classList.remove('is-loading')
    figure.classList.add('is-missing')
    img.replaceWith(replacement)
    return
  }
  replacement.classList.add('is-inline')
  img.replaceWith(replacement)
}

/** Read images referenced relative to a note's own folder or the vault root.
 * Legacy packaged media paths, remote URLs and data URLs are left alone by the
 * Markdown renderer. */
export async function hydrateNoteAssets(
  root: ParentNode | null | undefined,
  noteRelPath: string,
): Promise<void> {
  if (!root || !noteRelPath) return
  const images = [...root.querySelectorAll<HTMLImageElement>('img[data-note-src]:not([src])')]
  if (!images.length) return

  const pending = new Map<string, Promise<string>>()
  const request = (src: string): Promise<string> => {
    const existing = pending.get(src)
    if (existing) return existing
    const next = api.noteAssetData(noteRelPath, src)
    pending.set(src, next)
    return next
  }

  for (const img of images) {
    const raw = img.dataset.noteSrc?.trim() ?? ''
    if (!raw) {
      markMissing(img, '图片')
      continue
    }
    const src = decodedSource(raw)
    if (!src) {
      markMissing(img, raw)
      continue
    }
    const figure = img.closest<HTMLElement>('.note-figure')
    img.addEventListener('load', () => figure?.classList.remove('is-loading'), { once: true })
    img.addEventListener('error', () => markMissing(img, raw), { once: true })

    void request(src)
      .then((dataUrl) => {
        if (!img.isConnected) return
        img.src = dataUrl
      })
      .catch(() => {
        if (!img.isConnected) return
        markMissing(img, raw)
      })
  }
}
