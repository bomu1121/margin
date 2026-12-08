// Stable GitPane fixtures for offline panel development.
// Shapes mirror the host git.read / git.write capability results.

export type GitChangeKind =
  | 'modified'
  | 'added'
  | 'deleted'
  | 'renamed'
  | 'copied'
  | 'typechange'
  | 'untracked'
  | 'conflicted'
  | 'unknown'

export interface GitFileChange {
  path: string
  origPath: string
  index: string
  worktree: string
  untracked: boolean
  conflicted: boolean
  kind: GitChangeKind
}

export interface GitRepoSummary {
  id: string
  name: string
  path: string
  branch: string
  head: string
  upstream: string
  ahead: number
  behind: number
  staged: number
  unstaged: number
  untracked: number
  changed: number
  detached: boolean
  error: string
}

export interface GitRepoStatus extends GitRepoSummary {
  files: GitFileChange[]
  operation: string
}

export interface GitCommit {
  hash: string
  shortHash: string
  parents: string[]
  author: string
  email: string
  time: number
  refs: string[]
  subject: string
}

export interface GitBranch {
  name: string
  full: string
  kind: 'local' | 'remote'
  current: boolean
  upstream: string
  remote: string
}

export interface GitDiff {
  path: string
  staged: boolean
  patch: string
  binary: boolean
  truncated: boolean
  oldText?: string
  newText?: string
  fullText?: boolean
}

export interface GitCommitFile {
  path: string
  origPath: string
  status: string
  kind: GitChangeKind
}

export interface GitActionResult {
  ok: boolean
  output: string
  code: number
}

const now = 1_796_600_000

export const gitRepos: GitRepoSummary[] = [
  {
    id: 'wensu',
    name: 'wensu',
    path: 'D:\\Develop\\margin',
    branch: 'feat/plugin-mock',
    head: 'c41d9a7',
    upstream: 'origin/feat/plugin-mock',
    ahead: 2,
    behind: 1,
    staged: 2,
    unstaged: 3,
    untracked: 1,
    changed: 6,
    detached: false,
    error: '',
  },
  {
    id: 'plugin-demo',
    name: 'plugin-demo',
    path: 'D:\\Develop\\plugin-demo',
    branch: 'main',
    head: '9ad31c2',
    upstream: 'origin/main',
    ahead: 0,
    behind: 0,
    staged: 0,
    unstaged: 0,
    untracked: 0,
    changed: 0,
    detached: false,
    error: '',
  },
  {
    id: 'fixture-broken',
    name: 'fixture-broken',
    path: 'D:\\Develop\\fixture-broken',
    branch: 'main',
    head: '0000000',
    upstream: '',
    ahead: 0,
    behind: 0,
    staged: 0,
    unstaged: 0,
    untracked: 0,
    changed: 0,
    detached: false,
    error: 'fatal: unable to read repository index',
  },
]

export const gitStatus: GitRepoStatus = {
  ...gitRepos[0]!,
  operation: '',
  files: [
    { path: 'src/App.tsx', origPath: '', index: 'M', worktree: ' ', untracked: false, conflicted: false, kind: 'modified' },
    { path: 'src/lib/api.ts', origPath: '', index: 'M', worktree: ' ', untracked: false, conflicted: false, kind: 'modified' },
    { path: 'src/styles.css', origPath: '', index: ' ', worktree: 'M', untracked: false, conflicted: false, kind: 'modified' },
    { path: 'src/views/PluginView.tsx', origPath: '', index: ' ', worktree: '?', untracked: true, conflicted: false, kind: 'untracked' },
    { path: 'docs/OLD.md', origPath: '', index: ' ', worktree: 'D', untracked: false, conflicted: false, kind: 'deleted' },
  ],
}

export const gitCommits: GitCommit[] = [
  {
    hash: 'c41d9a7d0b4c6c2f6d0e3b9a1f5c7e2d8a4b6c10',
    shortHash: 'c41d9a7',
    parents: ['1a7c4e9d2b5f8a3c6d9e0b1f4a7c2e5d8b3f6a91'],
    author: 'Fixture Author',
    email: 'fixture@example.com',
    time: now - 420,
    refs: ['HEAD -> feat/plugin-mock', 'origin/feat/plugin-mock'],
    subject: 'feat(plugin): align plugin rail with shell tokens',
  },
  {
    hash: '1a7c4e9d2b5f8a3c6d9e0b1f4a7c2e5d8b3f6a91',
    shortHash: '1a7c4e9',
    parents: ['7f2d5b8e1a4c6f9d3b0e5a8c2f6d1b4e7a9c3f52'],
    author: 'Fixture Author',
    email: 'fixture@example.com',
    time: now - 2_700,
    refs: [],
    subject: 'fix(plugin): keep long diffs horizontally scrollable',
  },
  {
    hash: '7f2d5b8e1a4c6f9d3b0e5a8c2f6d1b4e7a9c3f52',
    shortHash: '7f2d5b8',
    parents: [],
    author: 'Second Author',
    email: 'second@example.com',
    time: now - 8_200,
    refs: ['origin/main'],
    subject: 'docs: record the plugin SDK contract',
  },
]

export const gitBranches: GitBranch[] = [
  { name: 'origin', full: 'refs/remotes/origin/HEAD', kind: 'remote', current: false, upstream: '', remote: '' },
  { name: 'origin/main', full: 'refs/remotes/origin/main', kind: 'remote', current: false, upstream: '', remote: 'origin' },
  { name: 'origin/feat/plugin-mock', full: 'refs/remotes/origin/feat/plugin-mock', kind: 'remote', current: false, upstream: '', remote: 'origin' },
  { name: 'feat/plugin-mock', full: 'refs/heads/feat/plugin-mock', kind: 'local', current: true, upstream: 'origin/feat/plugin-mock', remote: '' },
  { name: 'main', full: 'refs/heads/main', kind: 'local', current: false, upstream: 'origin/main', remote: '' },
]

export const gitDiff: GitDiff = {
  path: 'src/App.tsx',
  staged: false,
  binary: false,
  truncated: false,
  fullText: true,
  patch: [
    'diff --git a/src/App.tsx b/src/App.tsx',
    'index 1a2b3c4..5d6e7f8 100644',
    '--- a/src/App.tsx',
    '+++ b/src/App.tsx',
    '@@ -10,7 +10,10 @@',
    ' export function App() {',
    '-  return <main>Hello</main>',
    '+  return <main>',
    '+    <h1>Hello</h1>',
    '+    <p>Offline fixture</p>',
    '+  </main>',
    ' }',
  ].join('\n'),
  oldText: [
    'export function App() {',
    '  return <main>Hello</main>',
    '}',
  ].join('\n'),
  newText: [
    'export function App() {',
    '  return <main>',
    '    <h1>Hello</h1>',
    '    <p>Offline fixture</p>',
    '  </main>',
    '}',
  ].join('\n'),
}

export const gitCommitFiles: GitCommitFile[] = [
  { path: 'src/App.tsx', origPath: '', status: 'M', kind: 'modified' },
  { path: 'src/styles.css', origPath: '', status: 'M', kind: 'modified' },
  { path: 'src/lib/wensu-pane-mock.ts', origPath: '', status: 'A', kind: 'added' },
]

export const gitActionResult: GitActionResult = {
  ok: true,
  output: '[feat/plugin-mock c41d9a7] style: align plugin rail',
  code: 0,
}

export const gitFixtures = {
  repos: gitRepos,
  status: gitStatus,
  commits: gitCommits,
  branches: gitBranches,
  diff: gitDiff,
  commitFiles: gitCommitFiles,
  action: gitActionResult,
}
