#!/usr/bin/env bash
# Writes the seed corpora to DIR with their placeholders filled from ioc/,
# the way conformance/run.sh fills the fixtures: fuzz/corpus/ holds
# {{STRONG}}, {{STRONG_U}}, {{WEAK}}, {{BADPKG}} and {{PAD}}, never a payload.
# {{CUT}} is removed: it splits a campaign pattern a seed must spell out,
# so the committed seed is not itself confirmed by the scanner.
#
#   fuzz/seeds.sh DIR
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:?usage: fuzz/seeds.sh DIR}"

pick() { sed -e '/^#/d' -e '/^$/d' "$ROOT/ioc/$1" | sed -n "${2:-1}p"; }
STRONG="$(pick strong.txt 1)"
WEAK="$(pick weak.txt 1)"
BADPKG="$(pick bad-packages.txt 1)"
[[ -n "$STRONG" && -n "$BADPKG" ]] || { echo "seeds: the indicator set is empty or unreadable" >&2; exit 3; }
STRONG_U=""
for ((at = 0; at < ${#STRONG}; at++)); do
  printf -v hex '\\u%04x' "'${STRONG:at:1}"
  STRONG_U+="$hex"
done
PAD="$(printf '%280s' '')"
# sed reads a backslash, an ampersand and the delimiter in a replacement.
esc() { printf '%s' "$1" | sed -e 's/[\\&|]/\\&/g'; }

for dir in "$ROOT"/fuzz/corpus/*/; do
  target="$(basename "$dir")"
  mkdir -p "$OUT/$target"
  for seed in "$dir"*; do
    sed -e "s|{{STRONG_U}}|$(esc "$STRONG_U")|g" \
        -e "s|{{STRONG}}|$(esc "$STRONG")|g" \
        -e "s|{{WEAK}}|$(esc "$WEAK")|g" \
        -e "s|{{BADPKG}}|$(esc "$BADPKG")|g" \
        -e "s|{{PAD}}|$PAD|g" \
        -e "s|{{CUT}}||g" \
        "$seed" > "$OUT/$target/$(basename "$seed")"
  done
done
