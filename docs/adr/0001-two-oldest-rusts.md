<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0001: Rust 1.85 for the library, 1.92 for the window

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** Sebastien Rousseau

## Context

All our repositories promise the Rust of Debian Stable, now 1.85. `gtk4` 0.11 and the crates of GStreamer 0.25 ask for 1.92.

The last `gtk4` for Rust 1.85 is 0.10.3. We tried it: its `connect_compute_size` hands over a wrong pointer. The window asks there how much room it has, and its tests ended with a segmentation fault.

## Decision

The library keeps 1.85. The window and the decoder ask for 1.92 until Debian Stable has that.

## What follows

- CI builds the library with 1.85.1, and the window and the decoder with 1.92.0.
- Debian Stable cannot build the window. It could not before either: it has GTK 4.18, and the window needs 4.20.
- Do not go back to `gtk4` 0.10.3 to please an older Rust.
- Audio Player shares both parts, so [beonux-music](https://github.com/beonux/beonux-music) decides the same.
