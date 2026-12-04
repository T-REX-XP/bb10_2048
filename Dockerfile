FROM rust:1.100.1-bookworm

RUN apt-get update -qq \
    && apt-get install -y --no-install-recommends git llvm-14 python3 \
    && rm -rf /var/lib/apt/lists/* \
    && rustup toolchain install nightly-2026-12-04 --profile minimal --component rust-src

WORKDIR /work
