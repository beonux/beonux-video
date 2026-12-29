#!/usr/bin/env bash
# Decode a Matroska file in one process, take the pictures in another, and say what each costs.
# two-processes.sh FILE PARSER DECODER      for example: film.mkv h265parse vah265dec
set -euo pipefail

work="$(mktemp -d)"
trap 'kill $(jobs -p) 2>/dev/null || true; rm -rf "$work"' EXIT

# The decoder never opens the file: it gets it already open, as number 7.
gst-launch-1.0 -q fdsrc fd=7 ! matroskademux ! "$2" ! "$3" ! unixfdsink socket-path="$work/s" sync=true \
  7<"$1" >"$work/decoder" 2>&1 &
decoder=$!
for _ in $(seq 60); do [[ -S "$work/s" ]] && break; sleep 0.05; done
gst-launch-1.0 -v unixfdsrc socket-path="$work/s" ! \
  fpsdisplaysink text-overlay=false video-sink="fakesink sync=false" >"$work/window" 2>&1 &
window=$!

sleep 5
cost() {
  local ticks memory
  ticks="$(awk '{print $14 + $15}' "/proc/$2/stat")"
  memory="$(awk '/^Pss:/ {print int($2 / 1024)}' "/proc/$2/smaps_rollup")"
  echo "$1: $((ticks / 5)) % of one core, $memory MB"
}
cost decoder "$decoder"
cost window "$window"
grep -oE 'rendered: [0-9]+, dropped: [0-9]+' "$work/window" | tail -1
