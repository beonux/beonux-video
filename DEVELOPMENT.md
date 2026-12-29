# Development (beonux-video)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make test` | Format, lints, documentation, licences of crates, complexity, pages, tests | cargo-deny, rust-code-analysis-cli |
| `make coverage` | Fails below 100 percent of lines, functions and regions; of the decoder, of lines | cargo-llvm-cov, llvm-tools |
| `make bench` | Times each public step, and how long a person waits for a film, and fails above the limits | Rust |
| `make fuzz` | Sends each reader of messages whatever comes | cargo-fuzz, nightly Rust |
| `make damage` | Damages films by chance for a minute; none may hang the decoder | Rust, Python |
| `make lean` | Checks the proofs about the place in a film, the choice of subtitles and the end of a turn | Lean, by elan |
| `make licences` | Checks that every file names its licence | reuse |

See `AGENTS.md` for repository rules and versioning (`0.0.1` increments).
