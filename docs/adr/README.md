# Architecture decision records

Each file records one choice that could reasonably have gone the other way,
with the reasoning **and the cost**.

An entry that only says why something is good is not worth writing. Every record
here names what the decision makes worse, because that is the part you need when
you are deciding whether to change it.

If you disagree with one, open an issue and quote its number.

> If a record and the code disagree, **the code is the truth and the record is a
> bug.** Say so in an issue rather than assuming the code is wrong.

## The records

| # | Decision | Status |
|---|---|---|
| [0001](./0001-shell-only-with-no-language-runtime.md) | Shell only, with no language runtime | Accepted |
| [0002](./0002-exit-code-3-means-the-scan-could-not-run.md) | Exit code 3 means the scan could not run | Accepted |
| [0003](./0003-evidence-lives-in-a-temporary-directory.md) | Evidence lives in a temporary directory | Accepted |
| [0004](./0004-node_modules-is-not-scanned.md) | node_modules is not scanned | Accepted |
| [0005](./0005-machine-checks-list-recent-changes-only.md) | Machine checks list recent changes only | Accepted |
| [0006](./0006-scan-roots-are-confirmed-not-guessed.md) | Scan roots are confirmed, not guessed | Accepted |
| [0007](./0007-forks-and-archived-repositories-are-in-scope.md) | Forks and archived repositories are in scope | Accepted |
| [0008](./0008-the-sweep-window-starts-two-hours-early.md) | The sweep window starts two hours early | Accepted |
| [0009](./0009-a-known-actor-escalates-rather-than-dismisses.md) | A known actor escalates rather than dismisses | Accepted |
| [0010](./0010-restore-targets-are-read-before-they-are-offered.md) | Restore targets are read before they are offered | Accepted |
| [0011](./0011-pre-attack-commits-are-fetched-not-assumed-present.md) | Pre-attack commits are fetched, not assumed present | Accepted |
| [0012](./0012-the-operator-chooses-how-thorough-cleaning-is.md) | The operator chooses how thorough cleaning is | Accepted |
| [0013](./0013-history-rewriting-uses-filter-repo-when-it-is-installed.md) | History rewriting uses filter-repo when it is installed | Accepted |
| [0014](./0014-the-presentation-layer-holds-no-logic.md) | The presentation layer holds no logic | Accepted |
| [0015](./0015-no-ai-attribution-in-the-repository.md) | No AI attribution in the repository | Accepted |
| [0016](./0016-no-external-pager.md) | No external pager | Accepted |
| [0017](./0017-long-operations-show-progress.md) | Long operations show git's own progress | Accepted |
| [0018](./0018-engines-hide-standalone-guidance-when-driven.md) | Engines hide their standalone guidance when driven | Accepted |
| [0019](./0019-restore-is-offered-when-possible-and-explained-when-not.md) | Restore is offered when possible, and explained when it is not | Accepted |
| [0020](./0020-a-captured-function-prints-only-its-value.md) | A captured function prints only its value | Accepted |
| [0021](./0021-only-q-leaves-a-prompt.md) | Only an explicit q leaves a prompt | Superseded by [ADR-0022](./0022-q-quits-b-goes-back.md) |
| [0022](./0022-q-quits-b-goes-back.md) | q quits, b goes back | Accepted |
| [0023](./0023-the-entry-point-parses-before-it-runs.md) | The entry point parses before it runs | Accepted |
| [0024](./0024-a-prompt-inside-a-loop-must-not-share-its-stdin.md) | A prompt inside a loop must not share its stdin | Accepted |
| [0025](./0025-walk-the-filesystem-once-with-prune-and-checkpoint-it.md) | Walk the filesystem once, with -prune, and checkpoint it | Accepted; amended by [ADR-0063](./0063-a-hijacked-release-is-matched-by-name-and-version.md) |
| [0026](./0026-2-0-0-is-one-binary-built-against-a-conformance-corpus.md) | 2.0.0 is one binary, built against a conformance corpus | Accepted |
| [0027](./0027-development-and-testing-happen-in-a-container.md) | Development and testing happen in a container | Accepted |
| [0028](./0028-the-documentation-site-is-astro-starlight.md) | The documentation site is Astro Starlight, on a Node toolchain | Superseded by 0055 |
| [0029](./0029-host-state-is-read-through-one-boundary-and-can-be-supplied.md) | Host state is read through one boundary, and can be supplied | Accepted |
| [0030](./0030-2-0-does-not-checkpoint-a-scan.md) | 2.0 does not checkpoint a scan | Accepted; amended by [ADR-0059](./0059-a-scan-goes-riskiest-first-saves-findings-as-found-and-hashes-only-programs.md) and [ADR-0060](./0060-a-stopped-check-can-be-continued-from-its-last-save-point.md) |
| [0031](./0031-clean-strips-an-appended-payload-in-place-and-never-touches-git.md) | clean strips an appended payload in place, and never touches git | Accepted; amended by [ADR-0068](./0068-local-git-history-is-read-with-the-disk-s-rules.md) |
| [0032](./0032-the-guided-flow-changes-something-only-on-a-typed-yes.md) | The guided flow changes something only on a typed yes | Accepted |
| [0033](./0033-every-run-opens-with-the-banner-and-colour-changes-no-character.md) | Every run opens with the banner, and colour changes no character | Accepted |
| [0034](./0034-the-verdict-is-followed-by-what-to-do-and-rebuild-is-said-only-on-proof.md) | The verdict is followed by what to do, and "rebuild" is said only on proof | Accepted |
| [0035](./0035-the-guided-flow-is-four-calm-screens-answered-in-words.md) | The guided flow is four calm screens, answered in words | Accepted |
| [0036](./0036-github-is-checked-through-one-boundary-and-fixed-one-agreed-way-at-a-time.md) | GitHub is checked through one boundary, and fixed one agreed way at a time | Accepted |
| [0037](./0037-a-github-fix-is-planned-on-the-copy-pushed-on-a-yes-and-believed-when-github-shows-it.md) | A GitHub fix is planned on the copy, pushed on a yes, and believed when GitHub shows it | Accepted |
| [0038](./0038-windows-is-read-through-the-same-boundary-with-powershell-as-the-tool.md) | Windows is read through the same boundary, with PowerShell as the tool | Accepted |
| [0039](./0039-the-shell-machine-check-is-removed-and-the-corpus-holds-one-engine.md) | The shell machine check is removed, and the corpus holds one engine | Accepted |
| [0040](./0040-indicators-are-matched-through-escape-codes-as-well.md) | Indicators are matched through escape codes as well | Accepted |
| [0041](./0041-package-names-are-read-from-manifests-and-compared-whole.md) | Package names are read from manifests and compared whole | Proposed; amended by [ADR-0063](./0063-a-hijacked-release-is-matched-by-name-and-version.md) |
| [0042](./0042-python-startup-files-and-npm-s-own-files-are-checked-as-persistence.md) | Python startup files and npm's own files are checked as persistence | Proposed; amended by [ADR-0072](./0072-stock-hooks-and-startup-files-are-known-by-hash.md) |
| [0043](./0043-packages-use-layouts-the-binary-already-searches-and-are-bumped-by-pull-request.md) | Package in layouts the binary already searches, and bump by pull request | Accepted |
| [0044](./0044-a-guided-session-ends-on-what-it-came-to-and-offers-the-next-check.md) | End a guided session on what it came to, and offer the next check | Accepted |
| [0045](./0045-small-files-the-checks-read-are-compared-by-hash.md) | Compare the small files the checks read against the known hashes | Accepted; amended by [ADR-0065](./0065-a-font-is-read-whatever-font-extension-it-has.md) |
| [0046](./0046-purge-evidence-deletes-only-polinriders-own-copies.md) | Let `--purge-evidence` delete polinrider's own copies, and nothing else | Accepted |
| [0047](./0047-the-folder-and-computer-checks-read-weak-txt.md) | The folder and computer checks read `weak.txt` | Accepted |
| [0048](./0048-a-review-level-filename-list.md) | Add a review-level filename list | Accepted |
| [0049](./0049-the-computer-check-reads-authorized-keys.md) | The computer check reads `~/.ssh/authorized_keys` | Accepted; amended by [ADR-0069](./0069-fs-only-reads-a-home-only-when-it-is-named.md) |
| [0050](./0050-a-node-process-running-the-implants-script-is-the-implant.md) | A `node` process running a script from the implant's folder is the implant | Accepted |
| [0051](./0051-the-github-check-compares-known-hashes.md) | The GitHub check compares the small files against the known hashes | Accepted |
| [0052](./0052-content-patterns-at-the-confirmed-tier.md) | Match campaign patterns in file contents | Accepted; its rule that a pattern match is not stripped is superseded by [ADR-0058](./0058-the-var-z-and-global-i-tags-and-every-javascript-file.md) |
| [0053](./0053-release-downloads-are-counted-daily-with-our-own-kept-apart.md) | Count release downloads daily, with our own kept apart | Accepted |
| [0054](./0054-windows-autostart-names-worth-a-look.md) | Look at Windows autostart entries by name, and judge them by the files they run | Accepted |
| [0055](./0055-the-documentation-site-is-plain-astro.md) | Build the documentation site with plain Astro, not Starlight | Accepted; its analytics choice is superseded by [ADR-0066](./0066-usage-numbers-go-to-posthog-on-its-eu-cloud.md) |
| [0056](./0056-the-docs-are-versioned-by-release-line.md) | Keep a frozen copy of the docs for each release line | Accepted |
| [0057](./0057-the-repository-is-polinrider-scanner-from-3-0-0.md) | Rename the repository and its packages to polinrider-scanner, from 3.0.0 | Accepted |
| [0058](./0058-the-var-z-and-global-i-tags-and-every-javascript-file.md) | Confirm the var z and global.i tags, and read every JavaScript file | Accepted |
| [0059](./0059-a-scan-goes-riskiest-first-saves-findings-as-found-and-hashes-only-programs.md) | A scan goes riskiest first, saves each finding as found and hashes only programs | Accepted; amended by [ADR-0060](./0060-a-stopped-check-can-be-continued-from-its-last-save-point.md) and [ADR-0070](./0070-a-pipe-is-told-once-a-minute-that-a-step-is-still-running.md) |
| [0060](./0060-a-stopped-check-can-be-continued-from-its-last-save-point.md) | A stopped check can be continued from its last save point | Accepted; amended by [ADR-0071](./0071-fresh-is-accepted-with-apply.md) |
| [0062](./0062-a-github-action-runs-the-released-binary-pinned-by-hash-beside-the-vendored-copy.md) | Offer a GitHub action that runs the released binary pinned by hash, beside the vendored copy | Accepted |
| [0063](./0063-a-hijacked-release-is-matched-by-name-and-version.md) | A hijacked release is matched by name and version | Accepted |
| [0064](./0064-editor-and-app-startup-files-are-read-at-their-install-paths.md) | Editor and app startup files are read at their install paths | Accepted |
| [0065](./0065-a-font-is-read-whatever-font-extension-it-has.md) | A font is read whatever font extension it has | Accepted |
| [0066](./0066-usage-numbers-go-to-posthog-on-its-eu-cloud.md) | Send the site's and GitHub's usage numbers to PostHog, on its EU cloud | Accepted; amended by [ADR-0067](./0067-the-posthog-project-is-on-its-us-cloud.md) |
| [0067](./0067-the-posthog-project-is-on-its-us-cloud.md) | The PostHog project is on PostHog's US cloud | Accepted |
| [0068](./0068-local-git-history-is-read-with-the-disk-s-rules.md) | Read each local repository's history with the disk check's rules | Accepted; amended by [ADR-0073](./0073-no-git-reads-no-git-history.md) |
| [0069](./0069-fs-only-reads-a-home-only-when-it-is-named.md) | Under --fs-only, read a home only when it is named | Accepted |
| [0070](./0070-a-pipe-is-told-once-a-minute-that-a-step-is-still-running.md) | Tell a pipe once a minute that a step is still running | Accepted |
| [0071](./0071-fresh-is-accepted-with-apply.md) | Accept --fresh with --apply | Accepted |
| [0072](./0072-stock-hooks-and-startup-files-are-known-by-hash.md) | Know stock hooks and startup files by hash, and leave generated output out of the long-line review | Accepted |
| [0073](./0073-no-git-reads-no-git-history.md) | --no-git reads no git history | Accepted |
| [0074](./0074-total-reach-counts-downloads-and-clones-by-others.md) | Total reach counts release downloads and clones by others | Accepted; amended by [ADR-0075](./0075-reach-counts-unique-cloners.md) |
| [0075](./0075-reach-counts-unique-cloners.md) | Total reach counts unique cloners, not clones | Accepted |
| [0076](./0076-fuzz-the-parsers-in-their-own-crate.md) | Fuzz the parsers in their own crate, with ClusterFuzzLite | Proposed |
| [0077](./0077-build-linux-static-against-musl-and-install-it-with-one-line.md) | Build Linux static against musl, and install it with one line | Proposed |
| [0078](./0078-ask-for-support-in-a-dialog-that-frames-buy-me-a-coffee.md) | Ask for support in a dialog that frames Buy Me a Coffee | Accepted |
| [0079](./0079-ask-for-support-at-the-terminal-only-after-a-clean-run.md) | Ask for support at the terminal, and only after a clean run | Accepted |
| [0080](./0080-read-scripts-judge-launchers-by-shape-and-review-padding.md) | Read scripts, judge folder-open launchers by shape, and review padding | Proposed |

## Adding one

Copy [`template.md`](./template.md), take the next number, and link it from the
table above. Change an existing record only to correct it; if the decision
itself changes, write a new record and set the old one to
`Superseded by ADR-XXXX`.

Records are immutable in spirit. The history of what was believed, and when, is
the reason to keep them.
