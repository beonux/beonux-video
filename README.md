<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<p align="center">
  <img src="https://cloudcdn.pro/beonux-icons/v1/logos/beonux-icons.svg" alt="Beonux b logo" width="128" />
</p>

<h1 align="center">beonux-video</h1>

<p align="center">
  Watch videos, in Beonux and on other Linux desktops. In preparation.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-video/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-video/ci.yml?style=for-the-badge&amp;logo=github" alt="Build" height="28" /></a>
  <a href="https://github.com/beonux/beonux-video/tree/main"><img src="https://img.shields.io/badge/source-v0.0.1-fc8d62?style=for-the-badge&amp;logo=github" alt="Source v0.0.1" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/docs-guide-4349C8?style=for-the-badge&amp;labelColor=555555&amp;logo=readthedocs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-video"><img src="https://img.shields.io/ossf-scorecard/github.com/beonux/beonux-video?style=for-the-badge&amp;label=OpenSSF%20Scorecard&amp;logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="https://www.bestpractices.dev/projects/19077"><img src="https://img.shields.io/cii/percentage/19077?style=for-the-badge&amp;label=OpenSSF%20Best%20Practices&amp;logo=openssf" alt="OpenSSF Best Practices" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg?style=for-the-badge" alt="License: GPL-3.0-or-later" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/Rust-1.85-93450a.svg?style=for-the-badge&amp;logo=rust" alt="Rust 1.85 or later" height="28" /></a>
</p>

<p align="center">
  <img src="https://cloudcdn.pro/beonux-shell/v1/images/demo-1200-0.0.1.webp" alt="The Beonux desktop: the launcher and the control centre open, then the colours change from dark to light." width="100%" />
</p>

---

## Contents

**Getting started**

- [Install](#install)
- [Requirements](#requirements)
- [Quick Start](#quick-start)

**The beonux-video ecosystem**

- [The beonux-video ecosystem](#the-beonux-video-ecosystem)

**Reference**

- [Capabilities at a glance](#capabilities-at-a-glance)
- [Ecosystem comparison](#ecosystem-comparison)
- [Benchmarks](#benchmarks)
- [Features](#features)
- [Configuration](#configuration)
- [Examples](#examples)

**Operational**

- [When not to use beonux-video](#when-not-to-use-beonux-video)
- [Development](#development)
- [Security](#security)
- [Documentation](#documentation)
- [Stability guarantees](#stability-guarantees)
- [License](#license)

---

## Install

Nothing is released yet. Until then, build it yourself. [The plan](docs/IMPLEMENTATION-PLAN.md) says what is left, and [the page for packagers](docs/PACKAGING.md) how it gets into a distribution.

```sh
git clone https://github.com/beonux/beonux-video.git
cd beonux-video
make app
sudo make install
```

`sudo make install` puts the app, its decoder, its manual page and its entry for the launcher under `/usr`. `sudo make uninstall` takes them away again.

---

## Requirements

Rust 1.92 or later builds everything, with Git and Make. The library alone builds with 1.85, the version of Debian Stable. The library uses no crates but [beonux-common](https://github.com/beonux/beonux-common). The decoder needs Linux 6.2 or later, Rust 1.92, and GStreamer 1.24 or later with its base, good, bad and libav parts. The window needs GTK 4.20 as well, and a sound server that understands PulseAudio, such as PipeWire.

---

## Quick Start

```sh
cargo build --release --workspace
target/release/beonux-video decoder/tests/films/h264.mp4
```

A window opens and plays a film of two seconds. Name any film of yours in its place, or none and choose one in the window.

```sh
cargo run --example watch
```

The example goes through a film of ninety minutes at once: it plays, stops, jumps and plays faster. It prints the places and shows no picture.

```sh
cargo build --release -p beonux-video-decoder --bins --examples
target/release/examples/listen decoder/tests/films/h264.mp4
```

This program opens a film without a window, and says how many pictures and how much sound came.

---

## The beonux-video ecosystem

Start with the [Beonux website](https://beonux.com/) for a tour of the desktop, or read the [USB guide](https://github.com/beonux/beonux-core/blob/main/docs/LIVE-ISO.md) to try it on your computer.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | The website, beonux.com. | Discover |
| [beonux-wiki](https://github.com/beonux/beonux-wiki) | The handbook, from the first start to troubleshooting. | Discover |
| [beonux-typography](https://github.com/beonux/beonux-typography) | How Beonux uses type, as a website in English and French. | Discover |
| [beonux-core](https://github.com/beonux/beonux-core) | The system image, its installer and its image tests. | Install |
| [beonux-mac](https://github.com/beonux/beonux-mac) | A Mac app that puts Beonux beside macOS. In preparation. | Install |
| [beonux-iso](https://github.com/beonux/beonux-iso) | The earlier builder of a live USB key. Archived: beonux-core does this now. | Install |
| [beonux-calamares](https://github.com/beonux/beonux-calamares) | The earlier graphical installer. Archived: beonux-core does this now. | Install |
| [beonux-shell](https://github.com/beonux/beonux-shell) | The top bar, dock, launcher, control centre and lock screen. | Desktop |
| [beonux-makiniri](https://github.com/beonux/beonux-makiniri) | The window manager of Beonux, and a Mac app with the same layout. | Desktop |
| [beonux-settings](https://github.com/beonux/beonux-settings) | System Settings, one app for every setting. | Desktop |
| [beonux-ai](https://github.com/beonux/beonux-ai) | The offline assistant, off until you turn it on. | Desktop |
| [beonux-fonts](https://github.com/beonux/beonux-fonts) | Beonux Sans, its terminal cut, and fonts for other languages. | Desktop |
| [beonux-icons](https://github.com/beonux/beonux-icons) | The icons, for light and dark. | Desktop |
| [beonux-wallpapers](https://github.com/beonux/beonux-wallpapers) | The wallpapers, each for light and dark. | Desktop |
| [beonux-plymouth](https://github.com/beonux/beonux-plymouth) | The picture while the computer starts. | Desktop |
| [beonux-common](https://github.com/beonux/beonux-common) | The code that the Beonux apps share. In preparation. | Apps |
| [beonux-preview](https://github.com/beonux/beonux-preview) | Pictures and PDF files. In preparation. | Apps |
| [beonux-video](https://github.com/beonux/beonux-video) | Video Player. In preparation. | Apps |
| [beonux-music](https://github.com/beonux/beonux-music) | Audio Player. In preparation. | Apps |
| [beonux-terminal](https://github.com/beonux/beonux-terminal) | Terminal, for people who type commands. In preparation. | Apps |
| [beonux-calculator](https://github.com/beonux/beonux-calculator) | Calculator, with exact fractions, units and a list of sums. In preparation. | Apps |
| [beonux-app-store](https://github.com/beonux/beonux-app-store) | A small set of apps, each tried on Beonux, installed with one press. In preparation. | Apps |
| [beonux-text-editor](https://github.com/beonux/beonux-text-editor) | Write and change texts and code. In preparation. | Apps |
| [beonux-calendar](https://github.com/beonux/beonux-calendar) | Calendar, kept in one file on the computer. In preparation. | Apps |
| [beonux-clock](https://github.com/beonux/beonux-clock) | Clock: world times, alarms, a stopwatch and timers. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-inventory](https://github.com/beonux/beonux-inventory) | Search everything that Beonux is made of. | System |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Playing | Play, pause and jump, never outside the film | Tested without a window |
| Playing | Six speeds, from half to double | Tested without a window |
| Playing | Say when each picture is due | Tested without a window |
| Choosing | Volume, muting, sounds and subtitles | Tested without a window |
| Messages | Hand over the list of sounds and subtitles, the words under the film, and what a person wants | Tested without a window |
| Films | MP4, MKV, WebM, AVI, MPEG and TS, read by a locked process | Tested without a window |
| Films | Damaged films: they play as far as they can, or it says why not | Tested without a window |
| Window | Play, pause, jump, volume, speed and full screen, by mouse, touch and keyboard | Tested with real films |
| Window | Light and dark, English and French | Tested with real films |
| Window | The media keys and the lock screen reach the film (MPRIS) | Seen in a test machine |
| Window | Other sounds, and subtitles from the film or from an `.srt` or `.vtt` file beside it | Tested with made films |
| Window | Four sets of colours: Beonux, Amber, Paper and Meadow | Contrast tested |
| Window | Go on with a film where you stopped, for the last 100 films | Tested with a made film |
| Window | A start page with the films to go on with and the newest ones in Videos, each with a picture out of the film | Tested with real films |
| Window | A small player with only the film, 377 pixels on its longer side, and three controls that come when you want them | Tested with a made film |

It will not play Windows Media files (`.wmv`, `.wma`), discs with copy protection, or streams from the internet.

---

## Ecosystem comparison

| Project | Start here for | What you get | What you need |
| :--- | :---: | :---: | :---: |
| beonux-video | Reading how it is built | A player in preparation, built to be read | Rust, GStreamer, GTK |
| Showtime | Watching a film today | A small player | GNOME parts |
| VLC | Unusual files, discs and streams | A complete player | Qt parts |

See [the comparison](docs/COMPARISON.md) for more projects.

---

## Benchmarks

| Scenario | Result | Environment |
| :--- | ---: | :--- |
| Say when a picture is due | 2 ns | Ryzen AI 9 HX 370, 29 December 2026 |
| Read a film with 60 tracks | 1.1 µs | The same |
| First picture of a 4K film from the decoder, on the graphics chip | 45 to 55 ms | The same |
| A jump in the window in a film of 160 x 90 pixels, until the picture is there | 16 ms | The same |

See [every step](docs/BENCHMARKS.md).

---

## Features

### A place that is always in the film

A jump lands where you asked, or at the nearer end. A pause, a new speed or a clock that goes back never moves the film.

### Pictures that are neither early nor late

Each picture has its time on the clock, at every speed. That time is exact to a thousand millionth of a second. The window follows its sound: when the sound comes late, the pictures wait, and when it stops, they go on without it. When a real screen shows the picture is not measured yet.

### Messages that trust nobody

A damaged film may take over the process that reads it. So the window takes a list of sounds, a subtitle or a size only when it can be. It cuts what is too long and removes signs that no eye can see. Everything else is refused.

### A decoder that reaches nothing else

A process of its own reads the film. Before it reads the first byte it gives up the files of the person, the network, other programs and all devices but the graphics chip. A film that this chip can read stays on it, also in 4K, and nothing is copied. Thousands of films that were damaged by chance did not make it hang.

### Controls for a finger

Every control has 44 by 44 pixels or more. The Beonux symbol at the top left opens the menu, as in every Beonux app. The controls go away while a film plays, and come back with a touch, a movement or a key. Each control has a name for people who hear the screen instead of seeing it.

### Rules with a proof

[Lean](proofs/VideoProofs/) shows on a model that the place never leaves the film, that a film never goes back by itself, that a jump lands where it was asked or at an end, and that a picture is due exactly when the film comes to it. A choice of subtitles always comes back from its message. The list of films has 100 at most, and gives back the place that was written. The window hears of the end of a film once, after the last picture and the last sound. That the messages are read only where they are is proved in [beonux-common](https://github.com/beonux/beonux-common#checks). The tests try the same with 10,000 people who press what they like. [Anneal](proofs/anneal/alone/Spec.lean) checks on the compiled code when a film goes on without its sound: never while the sound moves, and always when it is late.

---

## Configuration

There is one choice, in the menu: the colours. Beonux follows the desktop, dark or light. Amber, Paper and Meadow stay as they are.

---

## Examples

```rust
use beonux_video::film::Time;
use beonux_video::{Film, Playing, Speed};

fn evening(film: Film, now: Time) -> Playing {
    let mut playing = Playing::new(film);
    playing.set_speed(Speed::Quick, now);
    playing.play(now);
    playing
}
```

[A complete example](examples/watch.rs) runs without a film.

---

## When not to use beonux-video

Do not use it yet when you want a finished player: it shows no subtitles that are pictures, as on a DVD or a Blu-ray disc.

---

## Development

```sh
make test
make coverage
```

[The guide](DEVELOPMENT.md) lists every command and what it needs.

---

## Security

The library refuses `unsafe`, opens no file and uses no network. The decoder is locked in with Landlock and seccomp. [The architecture](docs/ARCHITECTURE.md#the-decoder) lists what it may reach, and a test tries each row of what it may not. [The threat model](docs/THREAT_MODEL.md) says what is stopped and what is not. Report a weakness [privately](SECURITY.md).

---

## Documentation

- [User manual](docs/USER-MANUAL.md), also [in French](docs/USER-MANUAL.fr.md). Also in [the Beonux handbook](https://docs.beonux.com/manuals/video/)
- [Architecture](docs/ARCHITECTURE.md), and why [two versions of Rust](docs/adr/0001-two-oldest-rusts.md) and [a hand-over of our own](docs/adr/0002-hand-over.md)
- [Threat model](docs/THREAT_MODEL.md)
- [Dependencies](docs/DEPENDENCIES.md): what comes from elsewhere, and why
- [Check who signed it](docs/VERIFYING.md): commits, tags and files
- [Decisions](docs/adr/README.md): what was decided, and why
- [Packaging](docs/PACKAGING.md)
- [Plan](docs/IMPLEMENTATION-PLAN.md): what is done and what is left
- [Benchmarks](docs/BENCHMARKS.md)
- [How to contribute](CONTRIBUTING.md)
- [Beonux organisation](https://github.com/beonux)

---

## Stability guarantees

None before the first release: everything can change.

---

## License

The app is under [GPL 3.0 or later](LICENSE). The library in `src` is under [MIT](LICENSES/MIT.txt) or [Apache 2.0](LICENSES/Apache-2.0.txt), as you prefer.
The Beonux symbol in the menu button is a mark and not a part of these licences: all rights reserved.
