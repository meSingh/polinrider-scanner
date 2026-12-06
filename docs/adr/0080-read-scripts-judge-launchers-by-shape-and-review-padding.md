# 0080. Read scripts, judge folder-open launchers by shape, and review padding

| | |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-12-06 |

## Context

Up to 3.3.3 the folder check read confirmed indicators only in JavaScript,
TypeScript and build configs. Three loaders published in November 2026 live
elsewhere:

- A Python loader planted as `tests/conftest.py`, which pytest imports by
  itself, or as a `utils` package an entry file imports (SafeDep, 375
  repositories; a second victim's `tests/conftest.py` on issue #96).
- A Gradle launcher: a hidden `startApi` task that starts `node service` in
  the background from an extensionless `android/service`, and a hook that
  makes `preBuild` depend on it (issue #96, about 705 repositories; confirmed
  by code search on 2026-12-06).
- A TypeScript loader on the last line of `server.ts`, behind 268 spaces,
  about 1,460 to 1,520 characters, carrying its wallet only base64-encoded
  (SafeDep, 2026-11-28; issue #96).

The GitHub check already greps every file, so a repository the folder check
called clean could come back confirmed from the GitHub check.

The `tasks.json` check confirmed a folder-open task only when its text held
an indicator. The launcher outlives the payload: the font file behind it
changes name and extension from build to build (`.woff2`, `.lfk`, `.fml`,
`.orc`; StepSecurity, 2026-11-26), so a launcher can point at a payload no
indicator names.

Every recorded build hides its payload behind a run of blanks: 131 tabs or
more in configs, 268 spaces in `server.ts`, about 1,000 tabs in
`android/service`. A loader whose wallet has rotated carries no known string,
and the padding is what is left to see.

## Decision

- The folder check reads `.py`, `.gradle`, `.kts`, `.sh`, `.bash`, `.ps1`,
  `.bat`, `.cmd`, `.github/workflows/*.yml|yaml` and extensionless files up to
  1 MiB for confirmed indicators. A hit is confirmed ("script file contains an
  indicator") and never stripped: the loader is the whole file and other
  files may import it. Detection tooling and documentation are set aside as
  for JavaScript.
- A `tasks.json` with a folder-open task is confirmed on a known hash, on an
  indicator, or on its launcher shape: `node` started on a file whose
  extension is not a script's (`.js`, `.mjs`, `.cjs`, `.ts`, `.mts`, `.cts`,
  `.jsx`, `.tsx`), or a download (`curl`, `wget`, `iwr`, `irm` and the long
  PowerShell names) piped into a shell or interpreter. The file is read as
  VS Code reads it, comments and trailing commas allowed, and only tasks with
  `runOptions.runOn` set to `folderOpen` count. Anything else that runs on
  folder open stays review, and the review line names the command.
- Code after a run of 80 or more spaces or tabs on one line is review in
  JavaScript, TypeScript, build configs, Python and extensionless files.
- The Gradle launcher's commands and hook are weak signals and
  `android/service` is a review file name. `startApi` alone is not: it is too
  common.
- Local git history is judged by the same rules (ADR-0068): it reads scripts
  and the launcher shape too.
- The indicator set is found beside the binary only. The `./ioc` fallback in
  the current folder is removed: a folder being checked could supply its own
  indicator set.

## Consequences

- The Python, Gradle-launched and base64 TypeScript loaders are found by the
  folder check, as the GitHub check already found them.
- A person's own Python or shell detection script that lists wallets, outside
  the tooling paths, is confirmed. A string match cannot tell it from the
  Python loader, which is a file holding a wallet. A `.js` list was already
  confirmed the same way.
- Extensionless files include `LICENSE`, `Makefile` and the like. They are
  read only up to 1 MiB, and only for confirmed strings and padding.
- The shape rule confirms a folder-open task a project wrote itself if it
  starts `node` on a non-script file or pipes an installer into a shell. No
  project needs either when a folder opens; the line names what it matched so
  the operator can judge.
- `node` on an extensionless file, `node -e` and `node -i` are not a shape:
  they are ordinary, and the payload behind them is caught by the script and
  host checks or not at all.
- The padding review can flag generated code that aligns with long runs of
  spaces. None of 1,195 local JavaScript, TypeScript and Python files did,
  even at 60.
- A person who ran the binary from a source checkout without an `ioc/` beside
  it now has to pass `--ioc`.

## Related

- ADR-0045, known hashes, still checked first for `tasks.json`.
- ADR-0047, weak signals, which carry the Gradle strings.
- ADR-0058, every JavaScript file is read; this extends the same reading to
  scripts.
- ADR-0068, local git history judged by the disk's rules.
