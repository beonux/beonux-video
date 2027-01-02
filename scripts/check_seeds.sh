#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Every seed once through its fuzz target, with the normal compiler and all the checks of a debug
# build. The seeds reach every place that hours of random input have reached, so a fault that came
# back is seen here and not only in the next fuzz run.
set -euo pipefail
cd "$(dirname "$0")/.."

# As cargo-fuzz builds them.
export RUSTFLAGS="${RUSTFLAGS:-} --cfg fuzzing"
cargo build --quiet --locked --manifest-path fuzz/Cargo.toml
crashes=$(mktemp -d)
trap 'rm -rf "$crashes"' EXIT

replay() {
  local name=$1 log=$crashes/$1.log
  if [ -z "$(ls "fuzz/corpus/$name" 2>/dev/null)" ]; then
    echo "$name: no seeds in fuzz/corpus/$name"
    return 1
  fi
  if ! cargo run --quiet --locked --manifest-path fuzz/Cargo.toml --bin "$name" -- \
    -runs=0 -artifact_prefix="$crashes/" "fuzz/corpus/$name" > "$log" 2>&1; then
    cat "$log"
    echo "$name: a seed fails"
    return 1
  fi
  echo "$name: $(find "fuzz/corpus/$name" -type f | wc -l | tr -d ' ') seeds, no fault"
}

for file in fuzz/fuzz_targets/*.rs; do
  replay "$(basename "$file" .rs)"
done
