<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Dependencies

What this repository takes from elsewhere, and why. `make dependencies` fails when a package has no reason here, when a reason is left over, and when a lock file names more packages than [dependency-baseline.txt](../dependency-baseline.txt) allows.

## In the program

| Package | Why it is there |
| :--- | :--- |
| `gstreamer` | Reads and plays sound and film. It is the binding for the GStreamer library that the system has. |
| `gstreamer-allocators` | Passes on a picture that lies on the graphics card without copying it. |
| `gstreamer-app` | Hands bytes to GStreamer and takes finished pieces from it, so the locked process needs no file name. |
| `gstreamer-video` | Says how a picture lies in memory: its width, its lines and its colours. |
| `gtk4` | Draws the window, its lists, buttons and texts. It is the binding for the GTK library that the system has; every Beonux app uses it. |

## On a Mac only

Audio Player takes its media keys from here, on macOS too. Linux never downloads these. They name each other, and `objc2-encode` comes with them. [ADR 0004](adr/0004-media-keys-of-macos.md) says why they are here.

| Package | Why it is there |
| :--- | :--- |
| `block2` | Hands macOS a function of ours, which it calls when a person presses a media key. |
| `objc2` | Calls the frameworks of macOS and keeps count of what they hand out. |
| `objc2-foundation` | The texts, numbers and lists of macOS, in which it is told about a song. |
| `objc2-media-player` | The framework behind the media keys and the song in the control centre. |
| `objc2-app-kit` | The picture that the control centre shows as the cover. |
| `objc2-core-foundation` | The size of that picture. |

## From Beonux

Taken from their repositories at one fixed commit.

| Package | Why it is there |
| :--- | :--- |
| `beonux-common` | Our own: the locked process, the shared memory and the messages between a window and its reader. |
| `beonux-look` | Our own: the colours, sizes and controls that every Beonux app shares. |
| `beonux-texts` | Our own: picks the language of the person and fills in the words. |

## Not in the program

| Package | Why it is there |
| :--- | :--- |
| `libfuzzer-sys` | Only for `fuzz/`, never in the program: it feeds the readers made-up input. |

## From the system

Libraries that the distribution installs and keeps up to date. The names are those of Ubuntu and Debian, for building.

| Library | Package |
| :--- | :--- |
| GStreamer 1.24 or later, with its base, good and libav plug-ins | `libgstreamer1.0-dev`, `libgstreamer-plugins-base1.0-dev` |
| GTK 4 | `libgtk-4-dev` |

## Something new

A new package needs the maintainer's yes by name, before it is added. The questions are: does the standard library do it, does a package that is already here do it, and how much would it take to write it here?
