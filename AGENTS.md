# Beonux Video Agent Instructions

beonux-video is Video Player, one of the three media apps of Beonux 0.0.1. What it shares with the others is in beonux-common.

- **Versioning:** Starts at `0.0.1` and increments by `0.0.1`.
- **Release names:** A release is called `beonux-video 0.0.1 (Prodigy)`. The name of the series is the one in the `AGENTS.md` of beonux-core. Tags and branches have the number only.
- **Branching:** Work on `feat/v<next-version>`; `main` stays empty until PR merge.
- **Architecture:** `docs/ARCHITECTURE.md` says what must hold. Change it before the code when they differ.
- **Decisions:** `docs/adr/` has the ones that are easy to undo by mistake. Read them before you change a version or a border.
- **Verification:** Run `make test`, `make coverage`, `make bench` and `make lean`, and name what you did not run.
- **Films:** The app never writes one. Tests use only films made for this repository.
- **Dependencies:** The state of playing uses none. A new one needs the owner's yes by name. Approved for the app: `gtk4`, `gstreamer`, `gstreamer-play`.
- **Proofs:** `sorry`, `admit`, `axiom` and `native_decide` stay out. Say "proved" only for what a theorem in `proofs/` states.
