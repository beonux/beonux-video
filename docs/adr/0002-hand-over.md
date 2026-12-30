<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0002: A hand-over of our own, and the window plays the sound

- **Status:** Accepted
- **Date:** 2026-12-29
- **Decided by:** Sebastien Rousseau, with the approval of the parts of GStreamer by name

## Context

The decoder reads the file of a stranger, so it counts as taken over. Finished pictures and sound must still reach the screen and the loudspeakers.

GStreamer has parts for that. `unixfdsink` hands pictures to another process, and we measured it: it is fast enough. But the process that sends can change a picture while the other one reads it, and the window would have to believe its numbers. `gstreamer-play` plays the sound itself, for which the decoder would have to reach the sound server. That server can also record.

## Decision

1. Pictures, sound and messages go through the hand-over of [beonux-common](https://github.com/beonux/beonux-common). The window checks every number before it uses it.
2. The decoder never reaches the sound server. The window plays finished sound.

## What follows

- A decoder that was taken over can show a wrong picture. It cannot listen, and it cannot make the window read beside the memory.
- The two processes have to keep picture and sound together by themselves. The sound leads; the pictures follow.
- The hand-over is our own code. It is fuzzed and its rules are proved in beonux-common, and three apps share it.
