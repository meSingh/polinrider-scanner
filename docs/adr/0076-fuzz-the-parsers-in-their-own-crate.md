# 0076. Fuzz the parsers in their own crate, with ClusterFuzzLite

| | |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-12-05 |

## Context

The scanner reads files an attacker wrote: build configs with a payload after
the last line, fonts that are really scripts, lockfiles, escaped loaders. The
conformance corpus pins what it must say about the files we know. It says
nothing about the files nobody has thought of, and a panic on one of those is
a scan that stops. A scan that stops reads, to a stressed user, much like a
scan that finished.

The binary has zero dependencies, and that is a promise the README and the
security policy make. A fuzzer needs `libfuzzer-sys` and a nightly
toolchain. OpenSSF Scorecard also counts fuzzing as a check.

## Decision

- `fuzz/` is a cargo-fuzz crate, `polinrider-fuzz`, in a workspace of its own.
  It depends on the scanner by path and on `libfuzzer-sys`. The scanner's own
  `Cargo.toml` and `Cargo.lock` do not change, so the shipped binary keeps
  zero dependencies. `fuzz/Cargo.lock` is committed.
- Four targets, each against the real indicator set in `ioc/`:
  `git_local::judge`, `strip::plan`, the four manifest readers and
  `unescape`. Each must answer or refuse; none may panic.
- The seed corpora in `fuzz/corpus/` are small files taken from the
  conformance fixtures, with the same placeholders. `fuzz/seeds.sh` fills
  them from `ioc/` when they are used, so no payload is committed and the
  self-scan needs no new exemption.
- ClusterFuzzLite runs the targets: five minutes with AddressSanitizer on a
  pull request that changes `src/`, `fuzz/`, `ioc/` or `.clusterfuzzlite/`,
  and an hour each week on `main`. Locally the targets build and run only in
  `./polinrider-sandbox`.
- A crash becomes a fix and a conformance case, like any other bug.

## Consequences

- Malformed input is exercised by something other than our imagination,
  every week, and before a change to a parser merges.
- Two moving parts the binary did not have: a nightly toolchain, pinned by
  date in `.clusterfuzzlite/Dockerfile` and the sandbox image, and
  ClusterFuzzLite's actions, pinned by commit. Their own Docker images are
  pulled by the floating tag `v1`; we cannot pin those from here.
- The OSS-Fuzz builder's nightly (2025-09-05) is older than the crate's
  `rust-version`, so the image installs a newer one. When the builder moves
  past 1.98 the extra toolchain can go.
- Five minutes per pull request is a smoke test, not a search. A crash that
  needs hours turns up only in the weekly run, after the change has merged.
- The targets call public functions of the library. Renaming one breaks the
  fuzz build, which only CI notices, since `cargo test` does not build `fuzz/`.
- The sandbox image grows by a nightly toolchain and `cargo-fuzz`.

## Related

- ADR-0027, why everything that runs the scanner's code runs in the sandbox.
- ADR-0040, escape codes, which the `unescape` target exercises.
- ADR-0041, package names read from manifests, which the `manifest` target
  exercises.
