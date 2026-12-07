---
title: PolinRider indicator reviews
description: The PolinRider indicator set is checked against published sources every week. Every review, including the weeks with no change.
sidebar:
  label: Overview
  order: -99999999
---


This campaign rotates its signatures. An indicator set that matched in September
will not necessarily match in December, and a scanner that has quietly stopped
matching is worse than no scanner at all, because it returns a clean result that
somebody believes.

So the set is reviewed every week against the published sources, and each review
gets its own dated page here. **Entries are never edited or
deleted.** A review records what was known on one day; correcting it later
destroys the only thing it is good for. If a later review contradicts an earlier
one, the later entry says so and both stay.

The weeks that find nothing are the point. A run of *no change* entries is a
claim about the campaign. A gap in the dates is a claim about nobody checking.

## Reviews

Newest first.

| Date | Headline | Outcome | What it found |
|---|---|---|---|
| [2026-12-07](/news/indicator-reviews/2026-12-07/) | A fake ESLint task, a GitLab loader and a server that patches editors | 21 indicators added | One repository runs the same loader five ways, including a fake ESLint task that names no payload, and another fetches it from GitLab behind a fake API key. The loader server hands some victims to a second server that patches VS Code, Cursor and npm, on the same host as a recruiter tool that asks for a GitHub token. A hunt on the dossier found 202 more repositories and lures in git hooks and terminal profiles. Thirteen lure hosts at review, the second server, its folder, backups and marker |
| [2026-12-06](/news/indicator-reviews/2026-12-06/) | 4.0.0 reads Python and Gradle loaders and judges launchers by shape | 8 indicators added, 1 widened | The folder check now reads Python, Gradle, shell and workflow files and files with no extension, so the Python loader and the Gradle launcher are found on disk. A folder-open task is confirmed by its launcher shape, and long padding before code is a review line. Gradle launcher strings at review, and four patterns that close gaps from the last five reviews |
| [2026-11-30](/news/indicator-reviews/2026-11-30/) | PolinRider adds a Python loader that hides its next stage on Ethereum | 33 indicators added | PolinRider now plants a Python loader that reads its next stage from Ethereum transaction input data, and a TypeScript loader with a fourth wallet: 375 and 528 repositories. It was first reported in this repository's issue #96. The 0x1eef wallet moved to `95.135.181.84`. Nine attacker-owned npm names from June to November that earlier OpenSSF searches missed, HuntRole's hosts and two fake-font names. The folder check does not read `.py` files, so it misses the Python loader on disk: a maintainer decision |
| [2026-11-23](/news/indicator-reviews/2026-11-23/) | A missed report traces PolinRider back to npm releases from May 2025 | 61 indicators added | Nothing new was published this week. A 2026-10-30 OpenSourceMalware post that three reviews missed: nine hijacked npm releases from May 2025, three still on npm, and two 2026 loader variants marked `global.i='5-55'` that reached review only and are now confirmed. 53 hijacked releases of real packages, found by earlier reviews and held as comments, moved into `bad-package-versions.txt` from their OpenSSF records. Four of the five techniques carried last week were closed in 3.2.0 |
| [2026-11-16](/news/indicator-reviews/2026-11-16/) | A third wallet, ten hijacked npm packages and a stage that patches editors | 38 indicators added | A third operator wallet, twelve releases of ten hijacked npm packages, and a second stage that patches npm and the startup files of VS Code, Cursor, Discord and GitHub Desktop. The wallet, four C2 addresses, the persistence files and their markers, new fake-font names and four package names added. Three of the reports predate the 2026-11-09 review, which missed them. The loader inside `node_modules` is not read, and five gaps carried as open were already closed on `main` |
| [2026-11-09](/news/indicator-reviews/2026-11-09/) | A quiet week: no new reports and no new indicators | no change | Nothing new. The dossier is nineteen weeks old, the OpenSSF records that quote the campaign carry no unseen name, and no new analysis appeared in search. The `weak.txt` local-check gap is confirmed closed in 2.3.0 |
| [2026-11-02](/news/indicator-reviews/2026-11-02/) | MicrosoftSystem64 droppers reach 88 GitHub repositories through npm | 15 indicators added | Island's write-up of the `MicrosoftSystem64` ULID cluster, 88 GitHub repositories reached through npm dependencies. Eight more names in the ioredis and Redis OM impersonation family, two of them live on npm, a third C2 address and six dropper hashes. `pretty-logger`, named by Island, is a 2014 package and was left out. The dossier has not moved in eighteen weeks |
| [2026-10-26 (Socket)](/news/indicator-reviews/2026-10-26-socket/) | Socket's tracker read in full: 348 releases across 218 packages | 9 indicators added | Socket's tracker read in full for the first time, from the maintainer's browser after eight weeks of 403: 348 releases, 218 packages. Nine attacker-owned npm names added. Eighteen infected legitimate packages, two crates and the two Chrome extensions earlier reviews could not name are recorded with their malicious versions, not carried by name. 140 Go modules and 19 Composer packages are victims' repositories |
| [2026-10-26](/news/indicator-reviews/2026-10-26/) | No change: three new posts, none about PolinRider | no change | The dossier has not moved in sixteen weeks. Three new OpenSourceMalware posts read, none PolinRider: a podcast recap of the GhostAction copycat, and two on a Brotli CVE. 85 OpenSSF records match the campaign and every package name is already carried. `webrunc` (PyPI), named only in a spoken summary, not added. The 2026-10-19 and 2026-10-21 pull requests have merged |
| [2026-10-21](/news/indicator-reviews/2026-10-21/) | Microsoft names two MicrosoftSystem64 droppers; a package is poisoned again | 2 indicators added | A short window, two days after the 2026-10-19 review, whose pull request is still open. Two June `MicrosoftSystem64` droppers from the `toskypi` cluster, named by Microsoft Threat Intelligence and never carried: `utils-terminal` to `bad-packages.txt`, `logger-active` to `weak.txt`. `html-to-gutenberg` was poisoned again on 2026-10-11 and 2026-10-17, so its publisher account is still compromised. The `\u`-escape gap is confirmed closed |
| [2026-10-19](/news/indicator-reviews/2026-10-19/) | Eight rejected names are the attacker's, and a GhostAction copycat appears | 12 indicators added | Every analysis host but socket.dev is reachable again. The eight names rejected as substrings of live packages were re-checked under 2.1.0's whole-name rule and all added. Searching the OpenSSF database for last week's C2 found two more of the ULID dropper family, one still live on npm, and the agent renamed to `pkg-agent`. OpenSourceMalware found a GhostAction copycat reusing the fake-font launcher with no shared indicators: not added, but the existing `fa-solid-400.woff2` entry already flags it |
| [2026-10-12](/news/indicator-reviews/2026-10-12/) | Ten package names from April to July that earlier searches missed | 12 indicators added | The sandbox lost every analysis host except GitHub and the registries, so this is a weaker review than the last three. A wider search of the OpenSSF database found ten April–July package names the previous search shape missed: two named as PolinRider, eight installing the `MicrosoftSystem64` second stage. Nine to `bad-packages.txt`, one to `weak.txt`, plus a C2 address and the implant's `.vbs` launcher. Also found that the local check has never read `weak.txt` |
| [2026-10-05](/news/indicator-reviews/2026-10-05/) | Ethereum dead drop decoded: two wallets, eleven servers and 35 repositories | 83 indicators added | A second analyst team decoded the Ethereum dead drop end to end: two operator wallets, eleven C2 servers, 35 live repositories. It also showed that the `0xa322` wallet address in `strong.txt` has been in the wrong case since it was added, and settled the XOR-key boundary the 2026-09-28 entry could not. 55 package names lifted from the OpenSSF malicious-packages database, which turns out to be readable from here, five rejected as substrings of live packages. First current-variant font indicator. Two self-tests that failed for four weeks now pass |
| [2026-09-28](/news/indicator-reviews/2026-09-28/) | PolinRider is testing three fake font variants at once | 11 indicators added | The campaign is A/B testing three fake-font variants at once. Added the single-quoted `A8` marker, two XOR keys, the `.gitignore` machine fingerprint and `allowAutomaticTasks`. Reversed last week's rejection of the C2 paths: this build leaves them in plain text. The font indicators are a variant behind and cannot catch up as fixed strings. |
| [2026-09-21](/news/indicator-reviews/2026-09-21/) | A new campaign marker and two servers read off the blockchain | 8 indicators added | The `A8-` campaign marker, five Ethereum RPC resolvers and two NullReceiver C2 addresses read off the chain. CloudSEK's GHAPPIER report rejected as a separate loader family sharing victims, not infrastructure. Found one PolinRider post the previous week's sweep missed. |
| [2026-09-14](/news/indicator-reviews/2026-09-14/) | A backlog cleared: the ChainVeil and ViteVenom npm clusters added | 19 indicators added | The egress block on the analysis hosts lifted. Drained a backlog: the ChainVeil and ViteVenom npm clusters, the NullReceiver marker, wallet and C2. Three known-malicious names rejected as substrings of real packages. npm-CLI persistence found, not implemented. |
| [2026-09-07](/news/indicator-reviews/2026-09-07/) | Two npm package names and a blockchain node the set was missing | 3 indicators added | Two npm package names and one BSC RPC node, all gaps against the April 2026 dossier. Nothing new published upstream. |

## Sources checked every week

| Source | What it is | Reachable from the review environment |
|---|---|---|
| [OpenSourceMalware/PolinRider](https://github.com/OpenSourceMalware/PolinRider) | the primary dossier: README, YARA rules, CSV data drops | yes, by git clone |
| [opensourcemalware.com blog](https://opensourcemalware.com/blog) | the team's running coverage | yes, since 2026-09-14. Fetch a **post path** — the bare domain and `/blog/rss.xml` return an empty single-page-app shell, though `/blog` itself now server-renders the full post index. Enumerate every slug containing `polinrider` and check it off; following the posts a previous entry named misses the ones it missed |
| Web search | anything published in the last seven days, searched under the campaign name and under `MicrosoftSystem64` and `ForceMemo`, where new analysis often lands first | yes |
| [socket.dev tracker](https://socket.dev/supply-chain-attacks/polinrider) | current package counts | no, and it refuses automated fetches regardless |
| [safedep.io](https://safedep.io/) | the second team publishing primary teardowns of this campaign. Its article pages embed the indicator table verbatim in a `data-csv` attribute, which is a better source than the rendered HTML | yes, since first tested 2026-10-05. Needs `curl -L`: the un-slashed URL returns 308 |
| [OpenSSF `malicious-packages`](https://github.com/ossf/malicious-packages) | the machine-readable malicious-package database. Searching it for indicators already in `ioc/` finds the registry side of the campaign | yes, by git clone. Expect ~2 GB checked out, and do **not** use `--filter=blob:none` |
| [registry.npmjs.org](https://registry.npmjs.org/) and [pypi.org](https://pypi.org/) | not sources of indicators — the way to check one. A name going into `bad-packages.txt` must not itself be the name of a live legitimate package, and these answer that mechanically | yes, since first tested 2026-10-05, including the full `pypi.org/simple/` index |

The blocked hosts are a property of the sandbox the weekly job runs in, not of
the sources. Their content still reaches a review through search summaries,
which is enough to establish that something was published and roughly what it
said. It is **not** enough to lift an indicator from, and no entry here does.

As of 2026-09-14 the sandbox's egress allowlist has widened, and most of those
hosts — `opensourcemalware.com`, `checkmarx.com`, `stepsecurity.io`,
`securityonline.info`, `thehackernews.com` — now serve full content. `socket.dev`
still does not, and that one is a policy of the site rather than of the sandbox.
`medium.com` does not either, which cost the 2026-10-05 review a SlowMist report.
Re-check reachability every week regardless of what this table says; it has
changed once and can change back — and test hosts the table does not list, which
is how three of the rows above were found.

## What a review looks for

Two different things, with two different destinations.

| Found | Goes to | Decided by |
|---|---|---|
| **An indicator** — a string, package name, host, address, hash, implant path, process name | a line in [`ioc/`](https://github.com/meSingh/polinrider-scanner/tree/main/ioc/) | the reviewer, following the classification rule below |
| **A technique** — a change in how the campaign spreads, persists or hides | a new check in the scanner | the maintainer. A review describes it and stops |

The classification rule, from [`ioc/README.md`](https://github.com/meSingh/polinrider-scanner/blob/main/ioc/README.md) and not
negotiable: `strong.txt` only if a match means infection with no plausible
alternative; `weak.txt` if a legitimate project could contain the same string.
A false positive in `strong.txt` costs every user of this repository a panic. A
miss in `weak.txt` costs one line of review output. When the two are close,
choose `weak.txt`.

Nothing is ever invented. Every indicator traces to a named public source that
the reviewer actually read.

### Package names, since 2.1.0

The binary reads manifests and lockfiles for the packages they install and
compares names whole ([ADR-0041](https://github.com/meSingh/polinrider-scanner/blob/main/docs/adr/0041-package-names-are-read-from-manifests-and-compared-whole.md)).
Outside a manifest a name counts only where it stands on its own. So the rule
for `bad-packages.txt` changes:

- **Add** a name a public source ties to the campaign, unless it is itself the
  name of a live legitimate package. A registry that only serves the
  `0.0.1-security` placeholder for it means npm took it down: that is the
  attacker's name, and it goes in.
- **Being a substring of a longer live package is no longer a reason to
  reject.** `sass-format` is not found inside `sass-formatter` any more.
- **Ordinary words still belong in `weak.txt`.** A name like `hex-type` can
  stand on its own in prose or a stylesheet, where it would be a confirmed hit.
  Whole-name matching does not change that.

The eight names rejected on 2026-09-14 and 2026-10-05 as substrings of live
packages (`sass-format`, `typeorm-encrypt`, `clsx-tailwind`, `tailwind-anim`,
`tailwindcss-anim`, `tailwind-container-queries`, `webdev-conf`,
`tailwindcss-form`) are open again. The next review should re-check each
against its source and the registry under this rule, and record the outcome.
Earlier entries stay as they were written.

The [2026-10-19](/news/indicator-reviews/2026-10-19/) review did
that: all eight are attacker-owned, none is a live legitimate package, and all
eight are now in `bad-packages.txt`.

## Adding an entry

1. Copy [`docs-site/indicator-review-template.md`](https://github.com/meSingh/polinrider-scanner/blob/main/docs-site/indicator-review-template.md)
   to `docs-site/src/content/docs/indicator-reviews/YYYY-MM-DD.md`, dated in
   Asia/Kolkata, and fill in the date in its frontmatter.
2. Fill every section. The **considered and not added** section is not optional
   and is usually the most useful part: it is what stops the next reviewer
   re-deriving the same rejection.
3. Add a row to the table above, newest first. Its **Headline** cell is the
   review's title wherever it is listed, on Updates, in the feed and on its own
   page, and the site will not build without it. Write it as one line in sentence case, under 75 characters, that says what happened that
   week in plain words, like an article title. No date, no backticks or code,
   and never a line quoted from `ioc/strong.txt`. A week with nothing new says
   so plainly: "A quiet week: no new reports and no new indicators".
4. Once the draft pull request is open, change the entry's **Pull request**
   row to its number, linked:
   `[#NNN](https://github.com/meSingh/polinrider-scanner/pull/NNN)`, in a
   second signed commit on the same branch, before anyone merges. The entry is
   not merged yet, so this is not editing a past entry.
5. Update the **Indicator review** section at the end of the
   [main README](https://github.com/meSingh/polinrider-scanner/blob/main/README.md) with the new date and a two-line summary.
