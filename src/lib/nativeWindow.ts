import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'

function toHex(color: string): string | null {
  const hex = color.trim().match(/^#([0-9a-f]{6})$/i)
  if (hex) return `#${hex[1].toLowerCase()}`
  const rgb = color.match(/^rgba?\(\s*(\d+)[,\s]+(\d+)[,\s]+(\d+)/i)
  if (!rgb) return null
  return `#${[rgb[1], rgb[2], rgb[3]]
    .map((value) => Math.min(255, Number(value)).toString(16).padStart(2, '0'))
    .join('')}`
}

function currentSurfaceColor(): string | null {
  const root = getComputedStyle(document.documentElement)
  return toHex(root.getPropertyValue('--shell-canvas')) ?? toHex(getComputedStyle(document.body).backgroundColor)
}

export function installNativeWindowBackground(): void {
  const sync = () => {
    const color = currentSurfaceColor()
    if (!color) return
    void invoke('set_window_background', {
      color,
      label: getCurrentWindow().label,
    }).catch(() => {
      /* A non-Tauri preview has no native surface to paint. */
    })
  }
  sync()
  window.addEventListener('yb-theme-change', sync)
}
