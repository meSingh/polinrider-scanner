#!/usr/bin/env bash
# Prints code=true or code=false for $GITHUB_OUTPUT: false only when every file
# changed between BASE and HEAD is top-level Markdown (README, AGENTS and the
# rest), docs/ or docs-site/. The per-platform builds and the test suite are
# skipped then; the site has its own workflow, and the self-scan and Semgrep
# still run.
#
# Anything it cannot answer for certain counts as code: no base (a new
# branch, a manual run), a base not in the clone, or an empty diff.
#
# docs-site's options page is compiled into a test in src/cli.rs, which
# checks it against the man page, so it counts as code. So does the installer,
# docs-site/public/install.sh, which CI runs.
#
# Usage: code-changed.sh BASE HEAD
set -euo pipefail

base="${1:-}"
head="${2:-HEAD}"

if [[ -z "$base" || "$base" =~ ^0+$ ]] || ! git cat-file -e "${base}^{commit}" 2>/dev/null; then
  echo "code=true"
  exit 0
fi

files="$(git diff --name-only "$base" "$head")"
if [[ -z "$files" ]]; then
  echo "code=true"
  exit 0
fi

code="$(grep -Ev '^([^/]+\.md$|docs/|docs-site/)' <<<"$files" || true)"
code+="$(grep -Ex 'docs-site/src/content/docs/reference/options\.md' <<<"$files" || true)"
code+="$(grep -Ex 'docs-site/public/install\.sh' <<<"$files" || true)"

if [[ -n "$code" ]]; then
  echo "code=true"
else
  echo "code=false"
fi
