import type { Stats } from 'node:fs'
import { relative } from 'node:path'

const frontendDirs = new Set(['src', 'public'])

// Keep the dev watcher on frontend sources instead of maintaining a deny-list
// of every non-frontend directory (Rust targets, mobile builds, vault, docs,
// logs, scratch dirs). Watching those trees lets chokidar/HMR accumulate
// state: an 11+ GB Vite process was observed after a day-long session.
export function createWatchIgnored(rootDir: string) {
  return (file: string, stats?: Stats): boolean => {
    const rel = relative(rootDir, file).replaceAll('\\', '/')
    if (!rel || rel.startsWith('..')) return false
    const slash = rel.indexOf('/')
    if (slash !== -1) return !frontendDirs.has(rel.slice(0, slash))
    if (frontendDirs.has(rel)) return false
    // Root-level files are Vite entries, config files and env files.
    return stats?.isDirectory() ?? false
  }
}
