<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Plan of beonux-video

As of 30 December 2026, for version 0.0.1. Nothing is released yet. A step is done when its tests reach every line and its benchmarks and proofs are there.

## Done

| Step | What it is | Shown by |
| :--- | :--- | :--- |
| 1 | The state of playing: place, speed, volume, choice | `make test`, [Place.lean](../proofs/VideoProofs/Place.lean) |
| 2 | The words between window and decoder | [ask.rs](../tests/ask.rs), `make fuzz`, [Ask.lean](../proofs/VideoProofs/Ask.lean) |
| 3 | The decoder, locked in | [decoder.rs](../decoder/tests/decoder.rs), `make damage` |
| 4 | The window, in light and dark, in English and French | `make window` |
| 5 | Subtitles, other sounds, and the list of places | `make window`, [Lines.lean](../proofs/VideoProofs/Lines.lean), [Places.lean](../proofs/VideoProofs/Places.lean) |
| 6 | Media keys and lock screen (MPRIS), no sleep during a film | Seen in a test machine |
| 7 | `make install`, recipes for Arch and Debian, a manual page | `make verify-install`, [PACKAGING.md](PACKAGING.md) |

## Left

| What | Why it is open |
| :--- | :--- |
| Open each test film from Files, in the image of Beonux | needs an image that contains the player |
| Real computers: AMD, Intel, NVIDIA and an Intel Mac | one AMD computer was measured, the others were not tried |
| Films with 10 bits for each colour, and with high brightness (HDR) | not tried in the window |
| `gst-plugin-dav1d`, for AV1 without a chip that reads it | not tried |
| A jump in AV1 with a single whole picture: 966 ms instead of 300 | every picture before it must be decoded |
| A jump in an MPEG-2 file lands up to a second late | such a file has no table of its times |

## What the owner decides

- The release. [release.yml](../.github/workflows/release.yml) builds one on trial; a signed tag makes a draft.
- crates.io. `publish = false` stays in Cargo.toml until the whole family is released together. beonux-common goes first, as crates.io takes no dependency from Git.
