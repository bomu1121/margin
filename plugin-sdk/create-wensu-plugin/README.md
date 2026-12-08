# create-wensu-plugin

Local scaffold for Wensu panel plugins. It generates a Vite + Preact project with:

- a valid `plugin/plugin.json` (`apiVersion: 2`, `context: "workbench"`)
- the zero-dependency `wensu-pane.ts` SDK and `sdk.lock.json`
- a local fixture so the panel renders without a host capability call
- `src/lib/wensu-pane-mock.ts` plus Git / week / resource fixtures for offline capability development
- `npm run verify`, `npm run package` and `npm run install:local`

## Use it

From the `margin` repository:

```powershell
npm run create:plugin -- D:\Develop\my-plugin --id=my.plugin --name="My Plugin" --author="Me"
cd D:\Develop\my-plugin
npm install
npm run verify
npm run dev
```

Without the root script:

```powershell
node plugin-sdk/create-wensu-plugin/bin.mjs D:\Develop\my-plugin
```

Options:

| Option | Default |
| --- | --- |
| `--id=<id>` | `<folder>.workbench` |
| `--name=<name>` | folder name |
| `--author=<author>` | empty |
| `--description=<text>` | generated sentence |
| `--force` | replace a non-empty target |
| `--install` | run `npm install` after generating |

## Debug loop

Add this to `plugin/plugin.json`, install once, then edit `src/` with HMR:

```json
"devPaneUrl": "http://127.0.0.1:3944"
```

Only debug builds honor it; release builds clear the field. Remove it before packaging.

## Honest boundaries

- This is a repository-local generator, not an npm-published package yet.
- The template fixes the dev port at `3944`; change `vite.config.ts` if it collides.
- It does not include a GitHub release workflow; add one before publishing registry updates.
- The generated plugin still needs `npm install` and one local install before the host can discover it.
