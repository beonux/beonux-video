# Development (beonux-video)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make test` | Format, lints, documentation, licences of crates, complexity, pages, tests | cargo-deny, rust-code-analysis-cli |
| `make app`, `make install DESTDIR=…` | Builds the program and its decoder, and puts them where a package has them | GTK 4.20 |
| `make verify-install` | Installs into `target/stage`, and compares the files and the manual page with what they must be | GTK 4.20; groff for the layout of the page |
| `scripts/release.sh beonux-video source` | Writes the archives of a release into `dist/`, and sends nothing | Rust, Git |
| `make window` | The window: lints, every line, function and region reached by a test on a screen that nobody sees, and how long a person waits | GTK 4.20, xvfb, llvm-tools |
| `make coverage` | Fails below 100 percent of lines, functions and regions, of the decoder too | cargo-llvm-cov, llvm-tools |
| `make bench` | Times each public step, and how long a person waits for a film, and fails above the limits | Rust |
| `make seeds` | Replays every kept input through its fuzz target | a C++ compiler |
| `make fuzz` | Sends each reader of messages whatever comes | cargo-fuzz, nightly Rust |
| `make damage` | Damages films by chance for a minute; none may hang the decoder | Rust, Python |
| `make lean` | Checks the proofs about the place in a film, the choice of subtitles and the end of a turn | Lean, by elan |
| `make anneal` | Checks on the compiled Rust when a film goes on without its sound | cargo-anneal, as in [ci.yml](.github/workflows/ci.yml) |
| `make licences` | Checks that every file names its licence | reuse |

`make test` leaves the window out, so the library and the decoder build on a computer without GTK. A test of the window can also be run alone, and can save what it saw:

```sh
SHOTS=/tmp/pictures cargo test -p beonux-video-app --test window -- "narrow window"
```

`cargo run --release -p beonux-video-app --example cinema -- FILM` plays a whole film in the window. Each minute it says how far the film is behind the clock, how many pictures were shown, and the memory. With `60 40` after the name it goes to 40 places instead, and says how long each picture took.

`pre-commit install --hook-type pre-commit --hook-type pre-push` runs the quick checks before each commit and `make test` before each push.

An editor that knows containers opens `.devcontainer`, which has all that these commands need except Lean, Anneal and the fuzzers.

## Why 100 percent

The decoder opens files that strangers made. So the limit of `make coverage` is every line and every region, and not a number below it. With 95 percent, each change would need somebody to decide which lines may stay out. Those are often the lines for a broken file or a full disk.

A line that no test can reach is written in another way or taken out. The number says only that each line ran. Whether the answer was right is for the tests themselves, the fuzzer and the proofs.

## A release

1. The branch `feat/v<next>` holds everything for the release. Raise `version` in Cargo.toml by 0.0.1; `make pages` names every other file that must follow.
2. Start the workflow Release by hand. It is a trial, and keeps its files for a week.
3. Merge into `main`, and wait until its checks are green.
4. The owner signs and pushes the tag `v<version>`. The workflow checks the signature and makes a draft, and the owner publishes it.

See `AGENTS.md` for repository rules and versioning (`0.0.1` increments).
