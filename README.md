<p align="center">
  <a href="https://polinriderscanner.com/"><img src="docs/img/readme-banner.jpg" alt="meSingh/polinrider-scanner. Scanner and cleaner for PolinRider malware, for your computer, your GitHub account and your GitHub organisation. macOS, Windows and Linux."></a>
</p>

<p align="center">
  <a href="https://polinriderscanner.com/">Website</a> ·
  <a href="https://polinriderscanner.com/docs/">Docs</a> ·
  <a href="https://polinriderscanner.com/what-is-polinrider/">What is PolinRider?</a> ·
  <a href="https://polinriderscanner.com/github-action/">GitHub action</a> ·
  <a href="https://github.com/meSingh/polinrider-scanner/releases/latest">Latest release</a> ·
  <a href="https://buymeacoffee.com/msingh">Support the project</a>
</p>

<p align="center">
  <a href="https://github.com/meSingh/polinrider-scanner/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/meSingh/polinrider-scanner/ci.yml?branch=main&label=CI"></a>
  <a href="https://github.com/meSingh/polinrider-scanner/actions/workflows/semgrep.yml"><img alt="Semgrep" src="https://img.shields.io/github/actions/workflow/status/meSingh/polinrider-scanner/semgrep.yml?branch=main&label=Semgrep"></a>
  <a href="https://github.com/meSingh/polinrider-scanner/actions/workflows/codeql.yml"><img alt="CodeQL" src="https://img.shields.io/github/actions/workflow/status/meSingh/polinrider-scanner/codeql.yml?branch=main&label=CodeQL"></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/meSingh/polinrider-scanner"><img alt="OpenSSF Scorecard" src="https://img.shields.io/ossf-scorecard/github.com/meSingh/polinrider-scanner?label=OpenSSF%20Scorecard"></a>
  <a href="https://www.bestpractices.dev/projects/17497"><img alt="OpenSSF Best Practices" src="https://www.bestpractices.dev/projects/17497/badge"></a>
  <a href="https://www.bestpractices.dev/projects/17497/baseline-1"><img alt="OpenSSF Baseline level 1" src="https://www.bestpractices.dev/projects/17497/baseline"></a>
  <a href="https://github.com/meSingh/polinrider-scanner/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/meSingh/polinrider-scanner?label=release"></a>
  <a href="LICENSE"><img alt="Licence: MIT" src="https://img.shields.io/badge/licence-MIT-blue"></a>
  <img alt="macOS, Linux, Windows" src="https://img.shields.io/badge/platform-macOS%20%7C%20Linux%20%7C%20Windows-lightgrey">
  <a href="https://slsa.dev/spec/v1.0/levels#build-l2"><img alt="SLSA Build Level 2" src="https://slsa.dev/images/gh-badge-level2.svg"></a>
  <a href="https://buymeacoffee.com/msingh"><img alt="Buy me a coffee" src="https://img.shields.io/badge/Buy%20me%20a%20coffee-FFDD00?logo=buymeacoffee&amp;logoColor=black"></a>
</p>

> [!CAUTION]
> **Under attack right now?** Go straight to the
> [five steps](#remove-polinrider-malware-in-five-steps). The program asks one
> question at a time and tells you what it found in plain words before it offers
> to change anything.

## Remove PolinRider malware in five steps

Do them in this order. A computer that is still infected puts the malware back
within minutes.

### 1. Install it

```bash
brew install meSingh/tap/polinrider-scanner    # macOS and Linux
scoop bucket add mesingh https://github.com/meSingh/scoop-bucket
scoop install polinrider-scanner               # Windows
winget install meSingh.PolinRiderScanner       # Windows, without Scoop
```

The package managers put the program and its indicator set in place.

On a server without Homebrew:

```bash
curl -fsSL https://polinriderscanner.com/install.sh | sh
```

<details>
<summary><strong>Or download it and verify it yourself</strong></summary>

<br>

Download the archive for your computer from the
[latest release](https://github.com/meSingh/polinrider-scanner/releases/latest):
macOS (Apple silicon or Intel), Linux (x86_64 or arm64) or Windows (x86_64).
Verify it before you run it:

```bash
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify polinrider-v4.0.0-macos-arm64.tar.gz --repo meSingh/polinrider-scanner
```

Then unpack it and run it with no arguments:

```bash
tar -xzf polinrider-v4.0.0-macos-arm64.tar.gz
cd polinrider-v4.0.0-macos-arm64
./polinrider
```

Keep the `ioc/` folder beside the binary. That is the indicator set, and the
binary refuses to scan without it. On macOS the binary is not notarised, so
Gatekeeper stops the first run. Once you have verified it:
`xattr -d com.apple.quarantine ./polinrider`.

On Debian and Ubuntu, x86_64 and arm64, every release since 2.1.0 also carries
a `.deb`, attested like the archives. Verify it as above, then:

```bash
sudo apt install ./polinrider-vX.Y.Z-linux-x86_64.deb
```

Up to 2.3.0 the packages were called `polinrider-cleaner`. Homebrew moves an
existing install to the new name on `brew upgrade`. With Scoop, run
`scoop uninstall polinrider-cleaner`, then the install line above. The new
`.deb` removes the old package when it is installed. The winget package is
`meSingh.PolinRiderScanner`; the earlier `meSingh.PolinRiderCleaner` was never
published.

Releases before 3.0.0 were built when this repository was called
`meSingh/polinrider-cleaner`:
[verifying a release before 3.0.0](https://polinriderscanner.com/docs/reference/verifying-before-3/).
1.x, the shell tool, is frozen and still available from
[v1.0.9](https://github.com/meSingh/polinrider-scanner/releases/tag/v1.0.9).
Every release since 2.0 is on the
[Releases page](https://polinriderscanner.com/releases/).

</details>

### 2. Run it

```bash
polinrider
```

When it asks what to check, type `everything`. It checks this computer first,
then GitHub. GitHub checks need [`gh`](https://cli.github.com/) installed and
signed in; it checks that first and tells you what to run if not.

### 3. Type `yes`

It lists what it found and waits. After `yes` it cleans what it can and moves
the rest into quarantine. Every original is kept, and every run saves a full
report in your home folder.

### 4. Change every key and password

Do it from a different computer you trust, before you restore any branch:
GitHub tokens and SSH keys, npm tokens and cloud keys, anything in a `.env` file
and the passwords saved in your browser.

> [!IMPORTANT]
> If a crypto wallet or seed phrase was on that computer, move the funds now.
> This malware targets them specifically.

The full rotation list is under [Reference](#reference).

### 5. Clean your repositories

When it moves on to GitHub, pick `restore` where it is offered and type `yes`.
For each infected repository it offers only the fixes that apply:

| Choice | What it does |
|---|---|
| `restore` | Moves each branch back to the newest clean state on GitHub's own push record. Offered only where that record shows one. Never trusts commit dates, which this malware forges |
| `erase` | Rewrites history so the payload is in no commit, then shows how to reset every existing clone |
| `remove` | One new commit that takes the payload out. History is left as it is |
| `archive` | Puts a large infected notice at the top of the README, rewrites the description and makes the repository read-only. Removes nothing |
| `skip` | Leaves it |

Each one shows a dry run of exactly what would change on GitHub before it asks.
`all` applies one fix to every repository that can take it, behind a warning,
and goes ahead only when you type the organisation's name. The
[developer's guide](https://polinriderscanner.com/docs/guides/getting-rid-of-polinrider/)
covers the whole cleanup.

All clean? I keep this tool current on my own. If it saved you a bad day, [buy me a coffee](https://buymeacoffee.com/msingh).

## Where it cleans

The first screen asks what to check. Answers are words, never numbers.

| Answer | What it checks |
|---|---|
| `computer` | This computer: your whole home folder, plus login items, scheduled jobs, shell startup files, git and npm settings, running programs and open connections |
| `folder` | One folder of code. It suggests the code folders it finds |
| `account` | Every repository you own on GitHub, with every branch and tag |
| `organization` | Every repository, branch and tag of a GitHub organisation you belong to |
| `everything` | This computer first, then GitHub, one after the other |

## Signs you have it

- [`temp_auto_push.bat`](https://polinriderscanner.com/analysis/temp-auto-push-bat-polinrider/) in a project or a `.gitignore`
- [Code after `export default`](https://polinriderscanner.com/docs/found/code-after-export-default/) at the end of a config file
- A [`Trojan:NPM/PolinRider`](https://polinriderscanner.com/docs/found/trojan-npm-polinrider/) alert
- A [`tasks.json` that runs on folder open](https://polinriderscanner.com/docs/found/tasks-json-folder-open/)
- [A script in `fa-solid-400.woff2`](https://polinriderscanner.com/analysis/fake-woff2-font-javascript/), a font that is really code
- [Force-pushes you did not make](https://polinriderscanner.com/docs/found/is-my-repository-infected/)

## Why you can trust this scanner

**Safe to run.** Every check only reads. Nothing on your computer or on GitHub
changes until you type `yes`. Nothing is deleted: confirmed files move to a
quarantine folder, with a list of how to put each one back. Each fix on GitHub
is shown as a dry run first, and every push it makes is refused if someone
pushed after the check, so nothing newer is lost.

**Open to inspection.** Every line is public and MIT licensed. The binary is one
Rust crate with no runtime dependencies. Every commit is signed, every release
carries SLSA Build Level 2 provenance and `SHA256SUMS`, and every behaviour is pinned by a
case in [`conformance/`](conformance/).

**Proven and maintained.** It was built during a real cleanup on the author's
own account: 57 repositories and 304 refs. The indicators are reviewed against
published research every week, and every review is public.

### Verifying this repository

```bash
# every commit on main is signed; GitHub shows "Verified" on each one
git log --show-signature -1

# a release archive matches its checksum and its provenance attestation
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify polinrider-vX.Y.Z-linux-x86_64.tar.gz --repo meSingh/polinrider-scanner
```

<details>
<summary><strong>What each signal proves</strong></summary>

<br>

| Signal | What it actually proves |
|---|---|
| [OpenSSF Scorecard](https://scorecard.dev/viewer/?uri=github.com/meSingh/polinrider-scanner) | 18 automated checks: branch protection, pinned dependencies, token permissions, dangerous workflow patterns, release signing |
| [OpenSSF Best Practices](https://www.bestpractices.dev/projects/17497) | The project meets the Linux Foundation's open source security and quality criteria, with every answer and its evidence public |
| OpenSSF Baseline level 1 | Meets level 1 of the OpenSSF's security baseline, a set of controls mapped to frameworks such as the EU Cyber Resilience Act |
| Signed commits | Every commit was made by the key holder. This is the direct counter to the campaign's backdated-amend technique |
| Build provenance on releases | Each binary came from this repository's CI at that tag, unmodified |
| SBOM | From 4.0.0 on, an SPDX bill of materials is attached to every release and signed by GitHub's attestation service |
| Immutable releases | From 3.3.3 on, a published release's files and tag cannot be changed |
| Protected `main` | No force pushes, no deletions |
| Pinned action SHAs | No workflow here can change under you when a third party moves a tag |
| Updates wait a week | New releases of the actions the workflows pin are held for 7 days before Dependabot proposes them, the window in which hijacked releases usually get caught. Security fixes arrive at once |
| Zero runtime dependencies | The crate depends on nothing, so nothing is fetched to build it or to run it |
| No unsafe code | The compiler refuses to build any `unsafe` block (`unsafe_code = "forbid"` in `Cargo.toml`), and there are no dependencies to bring one in |
| A conformance corpus | Every behaviour is pinned by a case in [`conformance/`](conformance/) that argues for its expected result |

This repository was `meSingh/polinrider-cleaner` until 3.0.0, and releases
before 3.0.0 carry that name in their attestations:
[verifying a release before 3.0.0](https://polinriderscanner.com/docs/reference/verifying-before-3/).

</details>

## What the scan looks for

Every indicator lives in [`ioc/`](ioc/) and names its public source. The
[indicators page](https://polinriderscanner.com/what-is-polinrider/indicators/)
lists them all.

| Family | Where it is matched |
|---|---|
| Payload code | In file contents, including code hidden after `export default` |
| Malicious packages | Names and hijacked releases, read from manifests and lockfiles and compared whole |
| Files and paths | Names that are a sign on their own, such as `temp_auto_push.bat` |
| Known file hashes | SHA-256, whatever the file is named, such as a font that is really a script |
| Implant and access | Install paths, running programs and attacker SSH keys |
| Network | Campaign hosts and addresses, against live connections from `node` and Electron |

Only what no normal project could have is called infected. Anything a normal
project can also have is flagged for review.

## Keep PolinRider out with the GitHub action

[`meSingh/polinrider-action`](https://github.com/meSingh/polinrider-action)
(also [`action/`](action/) here) checks every push and pull request with the
same released binary, pinned by hash. A confirmed finding fails the check, so it
cannot merge, and its fix mode opens a pull request rather than touching your
branch. The [setup guide](https://polinriderscanner.com/docs/action/setup/) has
the workflow with current commit SHAs.

Or vendor the shell scanner and the indicator set into your own repository, so
the scan runs from code you control:

```bash
./ci/install-workflow.sh /path/to/your/repo
```

It commits nothing; review, then commit. If you vendored it from 2.1.0 or
earlier, re-run the installer with `--force`. [`ci/README.md`](ci/README.md)
compares the two and what each one trusts.

## Reference

<details>
<summary><strong>Without the questions</strong></summary>

<br>

```bash
polinrider check ~/code            # read-only scan of this machine and that folder
polinrider check --fs-only ~/code  # only the folder, nothing about this machine
polinrider check --apply ~/code    # move confirmed files into quarantine. Never deletes
polinrider clean ~/code/shop       # what it would cut out of an infected build config
polinrider clean --apply ~/code/shop
polinrider --help
```

`clean` strips a payload appended to a build config in place and keeps the
infected original in quarantine. It never touches git: nothing is staged,
committed, reset or stashed. `q` leaves the guided flow, and input that ends
stops the session.

| Exit code | Meaning |
|---|---|
| `0` | Clean against the current indicator set |
| `1` | Review items only |
| `2` | A confirmed indicator |
| `3` | The scan could not run. Nothing was checked |

A clean result means the current indicators were not found. It is not a
certificate.

</details>

<details>
<summary><strong>Should the computer be rebuilt?</strong></summary>

<br>

Sources disagree, so here is the rule this repository uses.

- **Persistence found**, meaning a login item, systemd unit, Run key, scheduled
  task, git hook, shell profile, an infected editor extension or a known
  implant: **rebuild**. Something is configured to run again.
- **Files in projects only, no persistence, and you can account for what ran**:
  quarantine, delete every local clone, rotate everything, keep scanning weekly.
  A rebuild is still safer if the machine holds production or financial access.

The tool says "rebuild" only when it has found proof that the payload ran on
that machine. Either way, credential rotation is not optional.

</details>

<details>
<summary><strong>Rotate every credential</strong></summary>

<br>

Assume everything reachable from the affected user account is in someone else's
hands. Do this from a machine you trust, **before** restoring any branch.

**First, the ones that grant repository write:**

- Every GitHub personal access token, classic and fine-grained
- Every SSH key **and signing key**
- **Deploy keys on every repository.** Routinely missed: `gh api /repos/OWNER/REPO/keys`
- Authorised OAuth apps and GitHub Apps
- Actions secrets and variables, at org, repo and environment level
- Self-hosted runner registration tokens; rebuild self-hosted runners from image

**Second, publish rights:**

- npm tokens plus 2FA reset. Check `npm token list` for tokens you did not create
- Packagist, PyPI, Go proxy, Docker Hub / GHCR, Chrome Web Store credentials

**Third, everything else the stealer could read:**

- Cloud keys: `~/.aws/credentials`, `~/.config/gcloud`, service account keys
- Every value in every `.env` on the affected machine
- Database, Redis and broker passwords
- Slack, Stripe, Twilio, SendGrid and payment gateway keys
- Vault tokens and kubeconfigs
- Browser-saved passwords, and session cookies via a forced global sign-out

**Cached git credentials survive a password change. Clear them:**

```bash
# macOS
git credential-osxkeychain erase <<< $'protocol=https\nhost=github.com'
# Windows
cmdkey /delete:git:https://github.com
# gh CLI, all platforms
gh auth logout && rm -f ~/.config/gh/hosts.yml
```

</details>

<details>
<summary><strong>Why a branch needs restore or remove</strong></summary>

<br>

There are two ways the payload reaches a branch, and they need opposite fixes.
If the branch was **force-pushed** to a rewritten history, GitHub's push record
still holds the earlier commit and `restore` goes back to it. If the payload
was **committed normally** on top, there is no earlier state to return to, so
`remove` or `erase` is the fix. The tool mirrors every repository into an
evidence folder before it changes anything, works out which case it is looking
at and offers only what applies.

</details>

<details>
<summary><strong>Organisation and computer hardening</strong></summary>

<br>

**GitHub organisation**

| Control | Why it matters for this specific attack |
|---|---|
| **Require signed commits**, org-wide | The single highest-value control. The propagation script amends and backdates commits; signing makes that immediately visible |
| Block force pushes and restrict deletions on **every** repo, no exceptions | One whitelisted "unimportant" repo is how an org gets in through the side door |
| Require PR review, dismiss stale approvals | Nothing reaches a default branch unseen |
| CODEOWNERS on `.vscode/`, `*.config.*`, `package.json`, lockfiles, `.github/workflows/` | The exact paths this malware writes to |
| Secret scanning and push protection, including a historical scan | Finds secrets the malware may have committed |
| Short-lived fine-grained PATs only; OIDC federation for cloud CI | Removes the long-lived tokens the stealer looks for |

**Developer computer**

```jsonc
// VS Code user settings.json
{
  "task.allowAutomaticTasks": "off",           // kills the folderOpen vector outright
  "security.workspace.trust.enabled": true,
  "security.workspace.trust.startupPrompt": "always",
  "terminal.integrated.allowWorkspaceConfiguration": false,
  "extensions.autoUpdate": false,
  "extensions.autoCheckUpdates": false
}
```

```bash
npm config set ignore-scripts true    # then allow per project where a build needs it
```

Pin exact dependency versions, commit lockfiles, use `npm ci --ignore-scripts`
in CI, and proxy your registry if you can.

**Keep scanning.** Weekly for a month, then monthly. Reinfection with a rotated
signature is documented behaviour, so a one-off scan is not enough.

</details>

## Indicator reviews

This campaign rotates its signatures, so the indicator set is reviewed weekly
against the published sources and every review is written down, including the
weeks that found nothing. Each review keeps its own dated entry, and entries are
never edited or removed:
[the indicator reviews](https://polinriderscanner.com/indicator-reviews/).

**Last reviewed: [7 December 2026](https://polinriderscanner.com/indicator-reviews/2026-12-07/).**

21 indicators added: a second server that patches VS Code, Cursor and npm after the loader runs, a
loader fetched from GitLab, a fake ESLint task, and thirteen lure hosts at review.

From 2.3.0, the folder and computer checks read `weak.txt` too (ADR-0047).
Up to 2.2.0, review-tier indicators reach only the CI scanner and the GitHub
checks.

## Documentation

The [documentation site](https://polinriderscanner.com/docs/) covers what the
campaign is, how it hides and every indicator this tool carries, with a guide
for each kind of cleanup.

## Using it with an agent

Point your agent at **[AGENTS.md](AGENTS.md)**. It follows the
[AGENTS.md](https://agents.md/) convention and tells an agent the fixed order of
operations, which commands are read-only, which ones need your explicit
confirmation, and how to read the output without drawing the wrong conclusion.

## Support the project

I build and maintain PolinRider Scanner on my own and keep its indicators current as the campaign changes.
If it saved you a cleanup, [buying me a coffee](https://buymeacoffee.com/msingh) helps me keep at it.

## Contributing

Issue and pull request templates are in [`.github/`](.github/). False positives
and missed detections are the two most useful things you can report. See
[CONTRIBUTING.md](CONTRIBUTING.md), [HACKING.md](HACKING.md) and
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Security issues in this tool go
through [SECURITY.md](SECURITY.md), not a public issue.

## Disclaimer

This is an **independent open source tool written by one person**. It is not a
product, and it is not affiliated with or endorsed by GitHub, Socket, OpenSSF,
any security vendor or any employer. The researchers cited in the indicator
reviews are the public source of the indicators; that is a citation, not a
partnership.

It is provided **as is, with no warranty and no liability**. You are responsible
for establishing that you are authorised to scan or modify whatever you point it
at, which matters most if that is an organisation account rather than your own.
The GitHub fixes push to GitHub and `--apply` moves files on your computer; both
run with your credentials, at your instruction, and the dry run exists so you
can read the plan first. Nothing here is legal or compliance advice.

**Read [DISCLAIMER.md](DISCLAIMER.md) before running this against anything you
cannot afford to break.**

## Licence

[MIT](LICENSE). Built and maintained by
[Mandeep Singh](https://polinriderscanner.com/about/).
