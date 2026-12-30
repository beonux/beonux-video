# Contributing to beonux-video

1. Read [the architecture](docs/ARCHITECTURE.md). A change to what must hold begins there.
2. Branch from `main` as `feat/v<next-version>` (never commit directly to `main`).
3. Run `make test` and `make coverage` locally and ensure all checks pass.
4. Add no unapproved third-party dependencies.
5. Open a pull request against `main`.

Write a test for each way it can go wrong, not only for the right one. See it fail once.
