// SPDX-License-Identifier: MIT OR Apache-2.0
//! A person watches a film.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_video::film::{Time, SECOND};
use beonux_video::play::LOUDEST;
use beonux_video::{Film, Playing, Speed, Track};

const LENGTH: Time = 100 * SECOND;

fn film() -> Film {
    let track = |number: u32, language: &str| Track {
        number,
        language: Some(language.to_owned()),
        name: None,
    };
    Film {
        length: Some(LENGTH),
        size: Some((1920, 1080)),
        turned: 0,
        sounds: vec![track(1, "en"), track(2, "fr")],
        subtitles: vec![track(5, "de")],
    }
}

#[test]
fn a_film_stands_still_until_somebody_lets_it_play() {
    let mut one = Playing::new(film());
    assert_eq!(
        (one.place(7 * SECOND), one.is_playing(7 * SECOND)),
        (0, false)
    );
    assert_eq!(one.due(SECOND), None);
    one.play(10 * SECOND);
    assert!(one.is_playing(10 * SECOND) && one.place(10 * SECOND) == 0);
    assert_eq!(one.place(13 * SECOND), 3 * SECOND);
    one.pause(13 * SECOND);
    assert!(!one.is_playing(90 * SECOND) && one.place(90 * SECOND) == 3 * SECOND);
    one.play(100 * SECOND);
    one.play(101 * SECOND); // a second press changes nothing
    assert_eq!(one.place(102 * SECOND), 5 * SECOND);
    assert_eq!(
        one.place(0),
        4 * SECOND,
        "a clock that goes back is not believed"
    );
    assert_eq!(one.film(), &film());
}

#[test]
fn a_film_ends_at_its_end_and_begins_again() {
    let mut one = Playing::new(film());
    one.play(0);
    assert!(one.is_playing(LENGTH - 1) && !one.is_over(LENGTH - 1));
    for now in [LENGTH, LENGTH + 1, LENGTH + SECOND, Time::MAX] {
        assert!(one.is_over(now) && !one.is_playing(now) && one.place(now) == LENGTH);
    }
    one.play(LENGTH + SECOND);
    assert_eq!(one.place(LENGTH + 3 * SECOND), 2 * SECOND);
}

#[test]
fn a_jump_lands_where_it_was_asked_or_at_an_end() {
    let mut one = Playing::new(film());
    assert_eq!(one.jump_to(40 * SECOND, 0), 40 * SECOND);
    assert_eq!(one.jump_by(-10, 5), 30 * SECOND);
    assert_eq!(one.jump_by(-31, 5), 0);
    assert_eq!(one.jump_by(i32::MIN, 5), 0);
    assert_eq!(one.jump_by(i32::MAX, 5), LENGTH);
    assert_eq!(one.jump_to(Time::MAX, 5), LENGTH);
    assert!(!one.is_playing(5), "a jump lets no film play");
    one.jump_to(50 * SECOND, 0);
    one.play(0);
    assert_eq!(one.jump_by(10, 5 * SECOND), 65 * SECOND);
    assert_eq!(one.place(6 * SECOND), 66 * SECOND, "it plays on");
}

#[test]
fn a_new_speed_keeps_the_place() {
    let mut one = Playing::new(film());
    one.play(0);
    one.set_speed(Speed::Double, 10 * SECOND);
    assert_eq!(
        (one.speed(), one.place(10 * SECOND)),
        (Speed::Double, 10 * SECOND)
    );
    assert_eq!(one.place(15 * SECOND), 20 * SECOND);
    one.set_speed(Speed::Half, 15 * SECOND);
    assert_eq!(one.place(25 * SECOND), 25 * SECOND);
    let percent = Speed::ALL.map(Speed::percent);
    assert_eq!(percent, [50, 75, 100, 125, 150, 200]);
    assert!(Speed::ALL.is_sorted());
}

#[test]
fn a_picture_is_due_when_the_film_comes_to_it() {
    for speed in Speed::ALL {
        let mut one = Playing::new(film());
        one.jump_to(7 * SECOND + 1, 0);
        one.set_speed(speed, 0);
        one.play(3 * SECOND);
        for place in (0..300).map(|count| 7 * SECOND + 2 + count * 33_366_667) {
            let due = one.due(place).unwrap();
            assert!(one.place(due) >= place, "it is not shown too early");
            assert!(one.place(due - 1) < place, "nor later than it must");
        }
        assert_eq!(
            one.due(SECOND),
            Some(3 * SECOND),
            "what is over is due at once"
        );
    }
}

#[test]
fn a_film_that_does_not_say_its_length_plays_on() {
    let mut one = Playing::new(Film::default());
    one.play(0);
    assert!(one.is_playing(1_000_000 * SECOND));
    one.set_speed(Speed::Half, 0);
    assert_eq!(
        one.due(Time::MAX),
        Some(Time::MAX),
        "a time can be no larger"
    );
    assert_eq!(one.jump_by(i32::MAX, 0), i32::MAX as Time * SECOND);
    assert_eq!((one.sound(), one.film().length), (None, None));
}

#[test]
fn a_size_that_comes_late_is_taken_once() {
    let heard = Film {
        size: None,
        ..film()
    };
    let mut playing = Playing::new(heard);
    playing.complete(None);
    assert_eq!(playing.film().size, None);
    playing.complete(Some((640, 360)));
    playing.complete(Some((64, 36)));
    assert_eq!(playing.film().size, Some((640, 360)));
}

#[test]
fn muting_keeps_the_volume() {
    let mut one = Playing::new(film());
    assert_eq!((one.volume(), one.is_muted()), (LOUDEST, false));
    one.set_volume(40);
    one.set_muted(true);
    assert_eq!((one.volume(), one.is_muted()), (0, true));
    one.set_muted(false);
    assert_eq!(one.volume(), 40);
    one.set_muted(true);
    one.set_volume(255);
    assert_eq!((one.volume(), one.is_muted()), (LOUDEST, false));
}

#[test]
fn only_sounds_and_subtitles_of_the_film_can_be_chosen() {
    let mut one = Playing::new(film());
    assert_eq!((one.sound(), one.subtitles()), (Some(1), None));
    assert!(one.choose_sound(2) && !one.choose_sound(3) && !one.choose_sound(5));
    assert_eq!(one.sound(), Some(2));
    assert!(one.choose_subtitles(Some(5)) && !one.choose_subtitles(Some(1)));
    assert_eq!(one.subtitles(), Some(5));
    assert!(one.choose_subtitles(None) && one.subtitles().is_none());
}

/// Ten thousand people press what they like. The film never leaves its ends, and without a
/// jump it never goes back.
#[test]
fn whatever_is_pressed_the_place_stays_in_the_film() {
    let mut state = 7_u64;
    let mut chance = move |end: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 24) % end
    };
    for _ in 0..10_000 {
        let mut one = Playing::new(film());
        let (mut now, mut last) = (0, 0);
        for _ in 0..20 {
            now += chance(20 * SECOND);
            let before = one.place(now);
            assert!(before >= last, "time goes on");
            let asked = chance(2 * LENGTH);
            match chance(6) {
                0 => one.play(now),
                1 => one.pause(now),
                2 => assert_eq!(one.jump_to(asked, now), asked.min(LENGTH)),
                3 => {
                    let by = chance(60) as i32 - 30;
                    let landed = one.jump_by(by, now) as i64;
                    let wish = before as i64 + i64::from(by) * SECOND as i64;
                    assert_eq!(landed, wish.clamp(0, LENGTH as i64));
                }
                _ => one.set_speed(Speed::ALL[chance(6) as usize], now),
            }
            last = one.place(now);
            assert!(last <= LENGTH);
        }
    }
}
