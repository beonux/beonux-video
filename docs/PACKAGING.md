<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Packaging beonux-video

For people who make a package for a distribution. Nothing is released yet; the addresses below are those that a release will have. [`pkg/`](../pkg/) has recipes for Arch Linux, Fedora, and Debian and Ubuntu. Before each release, CI builds the package on Ubuntu, Fedora and Arch Linux, installs it, uses it and takes it away.

## What you take

A release has these files, and `SHA256SUMS` over all of them:

| File | What it is |
| :--- | :--- |
| `beonux-video-VERSION.tar.gz` | The source, as Git has it at the tag |
| `beonux-video-VERSION-crates.tar.gz` | Every crate it needs. Unpack it after the source, over it. Then nothing is fetched |
| `beonux-video-VERSION-x86_64-linux.tar.gz`, `-aarch64-linux.tar.gz` | The built files, laid out as below |
| `beonux-video-VERSION.spdx.json`, `beonux-video-VERSION.cdx.json` | The list of parts, with licences and checksums, as SPDX and as CycloneDX |
| `PKGBUILD` | The recipe for Arch, with the checksums of this release |

## Check where it comes from

The tag is signed with the owner's key. The keys that count are those of [the owner's account on GitHub](https://github.com/sebastienrousseau.keys).

```sh
git tag -v v0.0.1
sha256sum -c SHA256SUMS
gh attestation verify beonux-video-0.0.1.tar.gz --repo beonux/beonux-video
```

The last line asks GitHub whether our release workflow built the file.

## Licence

The app is under `GPL-3.0-or-later`, its library under `MIT OR Apache-2.0`. The texts are in `LICENSES/`. `make deny` holds the list of licences that a crate may have, in [`deny.toml`](../deny.toml). The test films are `CC0-1.0` and are not installed.

## What it needs

| To build | To run |
| :--- | :--- |
| Rust 1.92 or later, make, pkg-config, Python 3 | Linux 6.2 or later, for the lock |
| GTK 4.20 or later, with its headers | GTK 4.20 or later |
| GStreamer 1.24 or later and its base plugins, with headers | GStreamer with the base, good and libav plugins, and the readers for MPEG and TS from the bad ones |
| | A sound server that understands PulseAudio, such as PipeWire |

- With `gst-plugin-va` the graphics chip reads the films. Without it the processor does.
- On Debian and Ubuntu the plugin for the sound server is a package of its own, `gstreamer1.0-pulseaudio`.
- The library alone builds with Rust 1.85, that of Debian Stable. The window does not build on Debian Stable, which has GTK 4.18. [ADR 0001](adr/0001-two-oldest-rusts.md) says more.
- The oldest Rust goes up only when a release says so in the changelog.

## Build without a network

```sh
tar xf beonux-video-0.0.1.tar.gz
tar xf beonux-video-0.0.1-crates.tar.gz
cd beonux-video-0.0.1
CARGO_NET_OFFLINE=true make build
make install PREFIX=/usr DESTDIR=/the/folder/of/your/package
```

Please keep `Cargo.lock`. The build uses `--locked`, and only these versions are tested.

## Where the files go

| File | Why there |
| :--- | :--- |
| `/usr/bin/beonux-video` | The program |
| `/usr/lib/beonux-video/beonux-video-decoder` | The locked process. The program looks for it in `../lib` beside its own folder, so any `PREFIX` works |
| `/usr/share/applications/org.beonux.Video.desktop` | The entry in the menu |
| `/usr/share/man/man1/beonux-video.1` | The manual page |
| `/usr/share/bash-completion/completions/`, `/usr/share/fish/vendor_completions.d/`, `/usr/share/zsh/site-functions/` | What each shell offers on Tab |
| `/usr/share/licenses/beonux-video/` | The licences. The recipes add `crates.txt`, with the licence text of every crate inside the program, as most of them ask |

`make verify-install` compares an installation with this list.

The menu entry names the icon `beonux-video-player`. It is not in this repository: it belongs to [beonux-icons](https://github.com/beonux/beonux-icons), with a licence of its own.

Two symbols in the window come from the same theme, and one such as Adwaita has neither: `pip-in-symbolic` and
`pip-out-symbolic`, for the small player. Without them the button shows the sign for a missing picture, and its name still says
what it does.

## Tests

- `cargo test --frozen` tests the library, with nothing but Rust.
- `cargo test --frozen -p beonux-video-decoder` plays the test films. It needs the plugins of GStreamer and a kernel that lets a process lock itself in, so it can fail in a build container.
- `make window` needs xvfb and is meant for our CI.

Please keep the lock. Without Landlock the player reads no film, on purpose.
