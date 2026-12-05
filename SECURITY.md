# Security policy

## Reporting a vulnerability

Report it privately through
[GitHub Security Advisories](https://github.com/meSingh/polinrider-scanner/security/advisories/new).
Do not open a public issue.

Include the version (`polinrider --version`), the exact command, and what an
attacker gains.

You get a first reply within 7 days. Once a fix is released, the advisory is
published with a CVE and credits you, unless you ask not to be named.

## Supported versions

| Version | Fixes |
|---|---|
| 3.x | Yes |
| 2.x | No. Upgrade to 3.x |
| 1.x shell tool | No. Frozen at v1.0.9 |

## In scope

- The `polinrider` binary
- The [GitHub Action](https://github.com/meSingh/polinrider-action)
- The release pipeline: a way to publish a binary that does not match its
  attestation or `SHA256SUMS`
- The indicator files in `ioc/`, where a crafted entry changes what the tool does

For example:

- A path where `--apply` deletes a file instead of quarantining it, or changes
  anything before you type `yes`
- A fix that can push over newer work, or restore a branch onto an attacker's commit
- A token or credential exposed in output, a report file, a clone URL or a
  process argument list
- Command injection through a repository name, branch name, file name or
  indicator file
- A crafted file that makes the scanner report clean on an infected machine
  or repository

## Not in scope

- False positives and ordinary missed detections. Use the
  [issue templates](.github/ISSUE_TEMPLATE).
- The PolinRider campaign itself. Report campaign findings to
  [Socket](https://socket.dev/supply-chain-attacks/polinrider) or the
  [OpenSourceMalware project](https://github.com/OpenSourceMalware/PolinRider).
- Help during an incident. Start with
  [order matters](https://polinriderscanner.com/docs/guides/order/) and rotate
  your credentials first.

## Before you run it

You are being asked to run a security tool during an incident, which is exactly
when you should be suspicious of one.

- **Check the download.** Every release has a build provenance attestation
  (SLSA Build Level 2) and a `SHA256SUMS` file:
  `gh attestation verify <archive> --repo meSingh/polinrider-scanner`.
  The full steps are in [verifying a release](https://polinriderscanner.com/docs/reference/verifying/).
- **One crate, no dependencies, no unsafe code.** The compiler refuses to
  build any `unsafe` block, and nothing is fetched to build or run it.
- **No network code of its own.** It reaches GitHub only through your own
  `git` and `gh`, and only for the account and organization checks.
- **Nothing changes until you type `yes`.** Confirmed files move to a
  quarantine folder with a list for putting each one back. Nothing is deleted.
- **Every commit on `main` is signed**, and every behaviour is pinned by a
  case in [`conformance/`](conformance/).
