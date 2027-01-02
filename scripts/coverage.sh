#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Which lines and regions of the decoder or of the window no test reaches: coverage.sh
# decoder|app. Linux only, and the window needs a screen, such as that of xvfb-run.
#
# A locked process cannot write its report when it ends. Its counters are therefore kept in
# a mapped file from the start (%c), which the lock leaves alone.
set -euo pipefail
cd "$(dirname "$0")/.."
part=$1
declare -A name=([decoder]=beonux-video-decoder [app]=beonux-video)
tools=${LLVM_BIN:-$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin}
target=${CARGO_TARGET_DIR:-$PWD/target}/coverage
reports=$(mktemp -d)
trap 'rm -r "$reports"' EXIT
export CARGO_TERM_COLOR=never CARGO_TARGET_DIR=$target LLVM_PROFILE_FILE="$reports/%p-%m%c.profraw"
export RUSTFLAGS="-Cinstrument-coverage -Cllvm-args=-runtime-counter-relocation"
# The window starts the decoder, which must be of the same build.
cargo build --locked -p beonux-video-decoder >"$reports/tests.log" 2>&1 || { cat "$reports/tests.log"; exit 1; }
cargo test --locked -p "beonux-video-$part" --lib --bins --tests >"$reports/tests.log" 2>&1 || { cat "$reports/tests.log"; exit 1; }
# The program itself is started by the tests.
programs=(--object "$target/debug/${name[$part]}")
while read -r program; do programs+=(--object "$program"); done \
  < <(sed -n 's/^ *Running .*(\(.*\))$/\1/p' "$reports/tests.log")
"$tools/llvm-profdata" merge --sparse --failure-mode=all "$reports"/*.profraw -o "$reports/all.profdata"
common=("${programs[@]:1}" --instr-profile "$reports/all.profdata" --ignore-filename-regex '/tests/|/support\.rs|/rustc/|/\.cargo/')
"$tools/llvm-cov" report "${common[@]}" "$PWD/$part/src"
"$tools/llvm-cov" show "${common[@]}" --show-line-counts-or-regions=false "$PWD/$part/src" |
  awk '/^\/.*:$/ { file = $0 } /^ *[0-9]+\| *0\|/ { print file, $0; missed = 1 } END { exit missed }'
"$tools/llvm-cov" export "${common[@]}" | python3 -I scripts/regions.py "$PWD/$part/src/"
