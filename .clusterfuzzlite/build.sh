#!/bin/bash -eu
# Builds the four fuzz targets with the sanitizer ClusterFuzzLite asks for,
# copies them to $OUT, and gives each one its seed corpus with the
# placeholders filled from ioc/ (fuzz/seeds.sh), so no payload is committed.
cd "$SRC/polinrider-scanner"
cargo fuzz build -O --fuzz-dir fuzz
release="fuzz/target/x86_64-unknown-linux-gnu/release"
for target in judge strip manifest unescape; do
  cp "$release/$target" "$OUT/"
done
fuzz/seeds.sh "$WORK/seeds"
for target in judge strip manifest unescape; do
  (cd "$WORK/seeds/$target" && zip -q -r "$OUT/${target}_seed_corpus.zip" .)
done
