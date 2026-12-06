# 0077. Build Linux static against musl, and install it with one line

| | |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-12-05 |

## Context

Up to 3.3.2 the Linux binaries were built for `*-unknown-linux-gnu` on
`ubuntu-latest`, which is Ubuntu 24.04 with glibc 2.39. Rust's standard
library links `pidfd_spawnp` and `pidfd_getpid` when the build machine has
them, and the binary then records a hard requirement on `GLIBC_2.39`
(`readelf -V` shows the requirement with no weak flag). A binary like that
does not start on Ubuntu 22.04, Debian 12, RHEL 9, Amazon Linux 2023 or
Alpine. Those are most of the servers people run, and servers that pulled or
built infected code are exactly what needs checking. The `.deb` carried the
same binary, so on Debian 12 `apt install` would succeed and the program
would then fail to start.

Servers also rarely have Homebrew, so there was no install path for them
shorter than six lines of `curl`, `sha256sum` and `tar`.

## Decision

- The Linux archives and `.deb` packages are built for
  `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`. The binary
  is static (`static-pie`), needs no C library at run time and starts on any
  Linux kernel the Rust target supports. The asset names do not change, so
  the tap, the action and anything that downloads by name keep working.
- The release and the beta build run the Linux binary in `debian:11`,
  `rockylinux:8` and `alpine:3` containers, and fail if it is not static.
- `docs-site/public/install.sh` is a POSIX `sh` installer served at
  `https://polinriderscanner.com/install.sh` and attached to every release.
  It reads the release's `SHA256SUMS` to learn the version and the archive
  name, downloads the archive by its exact tag, refuses it on a checksum
  mismatch, verifies the build provenance with `gh` when `gh` is installed and
  signed in (required with `--require-provenance`), unpacks one folder per
  version and links the binary onto the `PATH`. It needs no root: under
  `~/.local` for a user, `/usr/local` for root. It runs only
  `polinrider --version`, to check that the copy starts and finds its
  indicators.

## Consequences

- One set of Linux assets runs on every distribution in use, including the
  ones the old build could not start on.
- musl's allocator is slower than glibc's. A filesystem check of `/usr/lib`
  and `/usr/share` took about 5% longer with the musl build (6.9 s against
  6.7 s, warm cache, one x86_64 machine). The scan is bound by reading files,
  so this is the expected size of the cost; a scan heavy on small allocations
  could pay more. If that shows, a faster allocator would be a new dependency
  and needs its own record.
- A static binary does not use the system's name resolution configuration
  (NSS). polinrider makes no network calls itself; `git` and `gh` do, and
  they are the system's own programs, so this costs nothing today. It would
  if the binary ever resolved names itself.
- `curl | sh` trusts the site and its TLS for the script itself. The
  checksums come from GitHub, not the site, but a tampered script could skip
  them; that is why the page offers download, read, then run, and why the
  script is attached to each release, where it is covered by the attestation.
  Without `gh`, the checksum only proves the archive matches the release's
  own `SHA256SUMS`, both fetched from GitHub over TLS.
- BusyBox `wget` is refused, because some builds of it do not check the
  server's certificate. Minimal images need `curl` or GNU `wget`.
- The installer keeps every version it installed under its own folder and
  removes none; a user who upgrades often has old folders to delete by hand.

## Related

- ADR-0062, the action, which downloads the Linux archive by name and pins
  its hash: unaffected by the target change except for the new hashes.
