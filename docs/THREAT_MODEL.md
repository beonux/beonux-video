<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Threat model (beonux-video)

## What is protected

A person opens a film that somebody sent. The film may be made to take over the program that reads it. Then it must not reach the person's files, the network or other programs, and must not take over the window.

The border runs between the decoder and the window, as [Figure 1 of the architecture](ARCHITECTURE.md#how-it-is-built) shows. **From the first byte of a film on, the decoder counts as hostile.** The lock and the hand-over come from beonux-common, and [its threat model](https://github.com/beonux/beonux-common/blob/main/docs/THREAT_MODEL.md) covers them. This page has what Video Player adds.

## Threats

| # | Threat | What stops it | Shown by |
| :--- | :--- | :--- | :--- |
| T1 | The film reaches files, the network, other programs or a device | The decoder locks itself in before the first byte | each way tried free and locked in, [locked.rs](../decoder/tests/linux/locked.rs) |
| T2 | The lock cannot be closed, on an old Linux | Nothing is read, and the window says why | `the_window_hears_when_the_lock_does_not_close`, [serve.rs](../decoder/src/serve.rs) |
| T3 | The decoder opens more of the graphics chip than drawing needs | Only the node `renderD*` is named | `only_the_part_of_a_chip_that_draws_is_open`, [serve.rs](../decoder/src/serve.rs) |
| T4 | A list of sounds, a size or a subtitle that cannot be | The window takes a message completely or not at all | [ask.rs](../tests/ask.rs), the fuzz target `film`, [Ask.lean](../proofs/VideoProofs/Ask.lean) |
| T5 | A name or a subtitle that looks like a part of the window | Names become one row, signs that nobody sees go, and subtitles are plain text | `a_name_is_one_row_that_can_be_seen`, [ask.rs](../tests/ask.rs) |
| T6 | A damaged film hangs or ends the decoder | The window goes on, and a decoder that stands still says so by itself | "a damaged film" and others in [decoder.rs](../decoder/tests/decoder.rs), `make damage` |
| T7 | A subtitle file beside the film | At most 4 MB are read, by the library, which holds no `unsafe` | [lines.rs](../tests/lines.rs), the fuzz targets `line` and `srt` |
| T8 | Somebody reads which films a person has seen | The list of places has no name, no folder and no day, and only the person can read it | [places.rs](../src/places.rs), the fuzz target `places` |
| T9 | Another program opens something through the media keys (MPRIS) | Only files of this computer are opened, and wild numbers are brought into their range | [order.rs](../app/src/remote/order.rs) |
| T10 | On a Mac, a media key comes on another thread, or late | An order is only carried to the thread of the window, and a jump behind the end does not count | `macos_shows_the_song_and_its_keys_reach_the_player`, [mac.rs](../app/src/remote/mac.rs) |

## What is not stopped

- **Another program of the same person.** It can read the same films without us.
- **The processor and the memory.** A decoder may use as much as Linux gives it, until the window closes.
- **The driver of the graphics chip and Linux itself.** A fault there is a way out of the lock.
- **Somebody who has the film as well.** The list of places holds a checksum, so they can find out that this film is in it.
- **GStreamer in the window.** The window plays finished sound with it. It never gives it a byte of the film.

## Reports

A way past the lock, or a message that harms the window, is a vulnerability. [SECURITY.md](../SECURITY.md) says how to report it in private.
