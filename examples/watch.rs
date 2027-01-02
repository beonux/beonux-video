// SPDX-License-Identifier: MIT OR Apache-2.0
//! An evening with a film of ninety minutes, in one moment.
//!
//! `cargo run --example watch`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_video::film::{Time, SECOND};
use beonux_video::{Film, Playing, Speed, Track};

const MINUTE: Time = 60 * SECOND;

fn main() {
    let language = |number: u32, language: &str| Track {
        number,
        language: Some(language.to_owned()),
        name: None,
    };
    let mut playing = Playing::new(Film {
        length: Some(90 * MINUTE),
        size: Some((1920, 1080)),
        turned: 0,
        sounds: vec![language(1, "en"), language(2, "fr")],
        subtitles: vec![language(3, "en")],
    });
    let tell = |what: &str, playing: &Playing, now: Time| {
        let place = playing.place(now) / SECOND;
        println!(
            "{:>3} min  {what:<28} {:>2}:{:02}",
            now / MINUTE,
            place / 60,
            place % 60
        );
    };

    playing.play(0);
    playing.choose_sound(2);
    playing.choose_subtitles(Some(3));
    tell("it begins, in French", &playing, 0);
    playing.pause(20 * MINUTE);
    tell("the telephone rings", &playing, 20 * MINUTE);
    playing.play(35 * MINUTE);
    playing.jump_by(-10, 35 * MINUTE);
    tell("ten seconds back, go on", &playing, 35 * MINUTE);
    playing.set_speed(Speed::Quick, 45 * MINUTE);
    tell("it is late, a little faster", &playing, 45 * MINUTE);
    let end = playing.due(90 * MINUTE).unwrap_or_default();
    tell("the end", &playing, end);
}
