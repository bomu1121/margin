# Verification tools

These scripts require the packaged app (or `npm run tauri dev`) to be running
with CDP enabled:

```bash
WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222" \
  ./src-tauri/target/release/yebian.exe
```

Then:

```bash
npm run agent:baseline
npm run verify:agent
npm run verify:resume
npm run verify:cleanup
npm run verify:anchor
```

- `agent:baseline` prints live branch/worktree state, recent experiments, the short handoff and active limits. It refuses to run when `.agents/policy.json` fails validation.
- `verify:agent` runs the Node policy tests, checks registered root rules, context budgets, command/path references, archive boundaries, commit-message parsing and the pre-registered A/B/C ablation protocol. It does not execute a model ablation.
- `agent:ablation -- plan` writes blind public labels under `.agent-eval/` and keeps `operator-key.json` separate. `agent:ablation -- score --plan <file> --scores <file>` validates every score dimension and applies the configured median threshold.
- `verify:perf` compares built JS/CSS raw and gzip sizes plus every active agent-context budget against `.agents/performance-budget.json`. `perf:capture` is the explicit baseline update.
- `perf:runtime:capture` and `perf:runtime:check` require the dev app on CDP 9222. They reload `/note` three times and compare median navigation, DOM-node, JS-heap, layout and style-recalculation metrics.
- `verify:resume` uses a temporary vault, a local OpenAI-compatible mock and a
  saved DeepSeek key. It checks: failed usage is kept, resume only repeats the
  missing call, final usage is 2M/2M ¥80, full retry clears checkpoints, and the
  two-part MiMo ASR failure only retries part 2.
- `verify:cleanup` checks that “clear finished” keeps an error task with
  checkpoints, `clear_temp` reports kept jobs, and explicit cleanup removes it.
- ASR verification is skipped when no ASR key is saved. The mock is never a
  real provider and no request leaves the machine.
- Temporary vaults are named `yebian-verify-*`; the original vault/settings are
  restored in `finally`. If a run is interrupted, check Settings → 数据与存储.

- `verify:anchor` creates a temporary note and annotation, forces an orphan, clicks the relocation button, and asserts the annotation moved to a current block. It needs the app on CDP 9222.
- `probe-ai-note.mjs <material> <label> <outdir>` starts one AI 成稿 job; `NOTE_TASK=<file>` replaces the default brief. The reusable 5-transcript visual-block regression (iframe metrics, dark/light screenshots, red lines, cleanup) is in [`../docs/VISUAL_BLOCK_AUDIT.md`](../docs/VISUAL_BLOCK_AUDIT.md).
- `probe-trace-agent.mjs "<note title>" [outdir]` runs the experimental agentic trace loop on an existing note through `production_trace_agent_probe`; it prints the trajectory and writes `report.json` / `report.md` / `facts.json`. It spends real model/search calls, writes facts to the note, and does not create a production job.
- `probe-cite-agent.mjs "<note title>" [outdir]` runs the minimal citation agent through `production_cite_note`; it prints note→source citations and saves `report.json` / `citations.json`. It writes `note_citations` only (no facts) and spends real model calls.
- `probe-cite-ui.mjs "<note title>" [quote]` creates one temporary citation, clicks 改原文 and 删除 through the real note rail, verifies both persist, and removes the temporary row. It does not touch the note body or existing citations.
- `probe-production-agent.mjs` starts a small text booklet job with `agent: true`, polls the job and the pending agent task, and prints step states plus the final note path/usage. It needs the dev app on CDP 9222 and a saved AI key; it spends a few cents of model calls.
- `probe-html-booklet.mjs` starts the experimental `html-booklet` chain on the Super Agent transcript; `probe-html-booklet.mjs <job-id>` resumes an existing job (cached chapters are reused). It prints chapter/render/pagecheck/judge steps and final artifacts.
- `node --experimental-strip-types tools/test-agent-gate.mjs` checks the deterministic submit gate: dirty metrics, a patch after the last inspect/review, review before a patch, and a missing review are all rejected.
- `verify-scrollbars.mjs` checks the native Codex-style scrollbars: tree/doc/rail plus facts/tags/sources are `scrollbar-width: thin`, light and dark thumbs use the measured Codex 12% alpha (asserted 0.10–0.14), the 10px native gutter is present on scrollable containers, and no custom `.yb-scrollbar` or legacy `.yb-scroll` DOM remains.
- `probe-codex-shell.mjs` reads the locally installed Codex `app.asar` (zero dependencies) and exports shell/scrollbar CSS tokens with resolved values. `--diff docs/codex-shell-baseline.json` reports version drift; `--asar`/`CODEX_ASAR` override discovery; `--rules <regex>` dumps matching layout rules. It does not extract components or business code. See [`../docs/CODEX_SHELL_PLAYBOOK.md`](../docs/CODEX_SHELL_PLAYBOOK.md).
- `audit-wizard.mjs` opens 制作 → 新建制作, walks 来源/模板/选项/确认, then switches to B站收藏 and audits at 1280×607, 1040×680 and 820×680. It checks fixed text boxes are optically centered (0.75px tolerance), compact badges do not inherit the 1.95 body line-height, text is not clipped, and the footer stays in the viewport. Writes `docs/wizard-audit.json`; exits non-zero on findings.
- `capture-history-shots.mjs` captures the pending queue / source library / 59-fact curation overview; `capture-split-shots.mjs` captures split dialog/result/undo on a real composite fact; `shot-page.mjs <path>` captures the current viewport.
- `shot-task-rail.mjs <prefix> [width] [height] [theme] [mode]` captures the production task dialog's right rail (full viewport + a padded rail clip) at the requested viewport and theme, then restores the original theme. It needs an open task dialog and the app on CDP 9222.
- `node --experimental-strip-types tools/test-annotation-anchor.mjs` runs the
  pure matcher cases without opening the app.
