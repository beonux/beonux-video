# Development (beonux-video)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make test` | Format, lints, documentation, licences of crates, complexity, pages, tests | cargo-deny, rust-code-analysis-cli |
| `make coverage` | Fails below 100 percent of lines, functions and regions | cargo-llvm-cov |
| `make bench` | Times each public step and fails above its limit | Rust |
| `make lean` | Checks the proofs about the place in a film and the choice of subtitles | Lean, by elan |
| `make licences` | Checks that every file names its licence | reuse |

See `AGENTS.md` for repository rules and versioning (`0.0.1` increments).
