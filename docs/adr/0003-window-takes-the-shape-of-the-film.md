<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0003: The window takes the shape of the film

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** Sebastien Rousseau

## Context

A film is seldom as wide as the window that shows it. The rest is black: above and below a wide film, or left and right of an old one. A person then moves the edges by hand, for every film again.

## Decision

1. The window takes the shape of its film, in the film's own size if there is room.
2. It is at least as wide as the controls, and at most 78.6 % of each side of the room on that screen.
3. A window that the desktop or a person has placed keeps its size, and shows something black instead of cutting the film.

## What follows

- In most cases nothing black is beside a film.
- The window changes its size when the next film has another shape.
- A desktop that puts windows in a row decides about the height by itself.
