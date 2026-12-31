<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0004: The media keys of macOS, in one file with `unsafe`

- **Status:** Accepted
- **Date:** 2026-12-31
- **Decided by:** Sebastien Rousseau

## Context

Audio Player also comes to the Mac. People expect the keys for play, pause and the next song to work there, and the song to stand in the control centre. macOS offers both only through its Media Player framework. A Rust program can call that framework only in `unsafe` code, and our rule is `forbid(unsafe_code)`.

## Decision

One file, `app/src/remote/mac.rs`, may hold `unsafe` code. It calls the framework through `objc2-media-player` and the packages that come with it. The owner approved the file and each package by name. The same file reads whether macOS is light or dark, as GTK does not say it.

It offers the same as the way to Linux: a player tells what it does, and hears orders. The rest of the program does not know which of the two it talks to.

## Consequences

- `make names` names the file. Any other file with `unsafe` fails the check.
- Each call says why it holds.
- macOS may call us on any thread. So an order is only passed on to the thread of the window, and is carried out there.
- The control centre shows the title, the artist, the album, the length, the place and the cover. The cover needs `objc2-app-kit` and `objc2-core-foundation`. macOS reads it from a file that the player has written, never from the song.
- GitHub's Mac tests the file at every change. Nobody presses a real key there, so that stays a trial by hand.

## Alternatives considered

- **No media keys on the Mac.** Nothing new would come in, but a music app without them feels broken.
- **A helper in Swift.** It would need no package, but a second language, a second program and messages between the two.
