# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
FROM ubuntu:26.04@sha256:a8417def3fc37c2d8cf513fe69ef871d415a45a27847779fae461c5047710edd
# Rust comes with rustup, in the version that rust-toolchain.toml names.
RUN apt-get update -qq \
    && apt-get install -y --no-install-recommends \
        build-essential ca-certificates git make pkg-config python3 rustup \
        gstreamer1.0-libav \
        gstreamer1.0-plugins-bad \
        gstreamer1.0-plugins-base \
        gstreamer1.0-plugins-good \
        libgstreamer-plugins-base1.0-dev \
        libgstreamer1.0-dev \
        libgtk-4-dev \
        xvfb
USER ubuntu
ENV PATH=/home/ubuntu/.cargo/bin:$PATH
RUN rustup toolchain install stable --profile minimal --component rustfmt,clippy,llvm-tools \
    && cargo install --locked cargo-deny --version =0.22.3 \
    && cargo install --locked rust-code-analysis-cli --version =0.0.25 \
    && cargo install --locked cargo-llvm-cov --version =0.9.4
