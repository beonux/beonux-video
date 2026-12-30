// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long a person waits: for the first picture, after a jump, and for the whole film.
//!
//! The film has 160 by 90 points, so this is the time of the way and not that of the decoder
//! of the graphics chip. `docs/BENCHMARKS.md` has the times of large films.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "../tests/linux/window.rs"]
mod window;

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    for name in ["h264.mp4", "vp9.webm", "two-sounds.mkv", "mpeg4.avi"] {
        linux::measure(name);
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::time::{Duration, Instant};

    use beonux_common::handover::words::Piece;
    use beonux_common::handover::Event;

    use crate::window::{self, Opened};

    pub fn measure(name: &str) {
        time(&format!("open {name}, first picture"), 300, || {
            took(|| first_picture(&mut window::open(name)))
        });
        let mut film = window::open(name);
        film.play().unwrap();
        time(&format!("jump in {name}"), 100, || {
            film.jump(1_000);
            let took = took(|| first_picture(&mut film));
            film.play().unwrap();
            took
        });
        time(&format!("all of {name}"), 300, || {
            film.jump(0);
            took(|| drop(film.play().unwrap()))
        });
    }

    fn took(step: impl FnOnce()) -> Duration {
        let start = Instant::now();
        step();
        start.elapsed()
    }

    /// The middle of 15 runs. The computers of the CI are slow and shared.
    fn time(name: &str, limit: u64, mut step: impl FnMut() -> Duration) {
        let mut runs: Vec<Duration> = (0..15).map(|_| step()).collect();
        runs.sort();
        let slow = 1 + 4 * u64::from(std::env::var_os("CI").is_some());
        println!("{name:<34} {:>7.1?}   limit {limit} ms", runs[7]);
        let limit = Duration::from_millis(limit * slow);
        assert!(runs[7] < limit, "{name} is too slow");
    }

    /// Take what comes until there is a picture.
    fn first_picture(film: &mut Opened) {
        let is_picture = |held: &Event| match held {
            Event::Card(..) => true,
            Event::Piece(held, _) => matches!(held.piece(), Piece::Picture(_)),
            other => panic!("no picture came, but {other:?}"),
        };
        while !is_picture(&film.window.hear().unwrap()) {}
    }
}
