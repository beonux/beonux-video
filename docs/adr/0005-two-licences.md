<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0005: The app is under the GPL, and its library has a freer licence

- **Status:** Accepted
- **Date:** 2027-01-01
- **Decided by:** The author of the code

## Context

Calendar, Calculator and Preview were under the GPL, Clock and the two players under `MIT OR Apache-2.0`. One desktop needs one rule.

## Decision

The window in `app` and the program in `decoder` that reads a film are under `GPL-3.0-or-later`. The library in `src` knows no window, and stays under `MIT OR Apache-2.0`.

## What follows

- Whoever passes on a changed app passes on its source too.
- Another project can take the library without taking the app. Nothing from the app may move into it.
- What was public before this day keeps the licence that it had.
