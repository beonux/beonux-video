// SPDX-License-Identifier: MIT OR Apache-2.0
//! The decoder as the window uses it: a process of its own, with the films of `films/`.
//!
//! This program has no test harness: it starts itself again for what a locked process may.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(not(target_os = "linux"), allow(missing_docs))]

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    linux::main();
}

#[cfg(target_os = "linux")]
mod linux {
    mod locked;
    mod plays;
    mod refuses;
    mod window;

    pub fn main() {
        if let Some(number) = std::env::args().nth(1) {
            locked::attempt(&number);
        }
        for (name, attempt) in TRIES {
            attempt();
            println!("ok    {name}");
        }
    }

    const TRIES: [(&str, fn()); 26] = [
        ("every kind of film plays to its end", plays::every_kind),
        ("pictures go on when the sound is over", plays::short_sound),
        (
            "a film stays on the graphics chip when it can",
            plays::on_the_chip,
        ),
        ("the film says what it is", plays::described),
        (
            "a jump lands at the picture that was asked for",
            plays::jumps,
        ),
        (
            "of many quick jumps only the last one counts",
            plays::many_jumps,
        ),
        (
            "a jump before the film is open counts too",
            plays::early_jump,
        ),
        (
            "another sound plays from the same place",
            plays::other_sound,
        ),
        (
            "the chosen subtitles come with their times",
            plays::subtitles,
        ),
        (
            "subtitles follow a jump and a speed",
            plays::moved_subtitles,
        ),
        (
            "at double speed a voice is as high as before",
            plays::double_speed,
        ),
        ("a film plays again after its end", plays::again),
        ("a slow window makes the decoder wait", plays::slow_window),
        ("a file that is no film is told", refuses::no_film),
        (
            "a kind of film that nobody can read is told",
            refuses::unknown,
        ),
        (
            "a film with one part that nobody can read plays",
            refuses::half_unknown,
        ),
        ("a picture that is too large is told", refuses::large),
        (
            "a cut or changed film never hangs the window",
            refuses::damaged,
        ),
        ("a gap in the times stops nothing", refuses::gap),
        (
            "a film without one good picture plays its sound",
            refuses::no_picture,
        ),
        ("a jump after a failure tries again", refuses::jump_after),
        (
            "a decoder with too few files says why",
            refuses::too_few_files,
        ),
        (
            "a decoder with wrong numbers says why",
            refuses::wrong_numbers,
        ),
        ("a decoder without a window says why", refuses::alone),
        ("a decoder ends when its window is gone", refuses::gone),
        ("a locked decoder reaches nothing else", locked::every_row),
    ];
}
