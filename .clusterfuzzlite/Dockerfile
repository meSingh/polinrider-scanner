# The image ClusterFuzzLite builds the fuzz targets in (fuzz/, ADR-0076).
# OSS-Fuzz's Rust builder, pinned by digest like every other image here.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:04d8f7402b077287a508306c1c16a2eddef2bcf99f12b6bb0cf7b3e00d904b23

# The builder's own nightly (nightly-2025-09-05) is older than the scanner's
# rust-version, 1.98, so cargo would refuse to build it. A newer nightly is
# installed and made the default, rather than lowering rust-version.
RUN rustup toolchain install nightly-2026-12-03 --profile minimal --component rust-src
ENV RUSTUP_TOOLCHAIN=nightly-2026-12-03

COPY . $SRC/polinrider-scanner
COPY .clusterfuzzlite/build.sh $SRC/
WORKDIR $SRC/polinrider-scanner
