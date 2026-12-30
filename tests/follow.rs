// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pictures stay with the sound.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_video::film::{Time, SECOND};
use beonux_video::follow::PATIENCE;
use beonux_video::words::clock;
use beonux_video::{Film, Follow, Playing, Speed};

const TICK: Time = SECOND / 60;

/// A film of a hundred seconds that plays since `now`, from the tenth second on.
fn playing(speed: Speed, now: Time) -> Playing {
    let mut playing = Playing::new(Film {
        length: Some(100 * SECOND),
        ..Film::default()
    });
    playing.set_speed(speed, now);
    playing.jump_to(10 * SECOND, now);
    playing.play(now);
    playing
}

#[test]
fn a_film_is_where_its_sound_is() {
    for (speed, factor) in [
        (Speed::Normal, 100),
        (Speed::Double, 200),
        (Speed::Half, 50),
    ] {
        let (mut film, mut follow) = (playing(speed, 0), Follow::new(10 * SECOND, 0));
        // This sound card is a hundredth too slow.
        for tick in 1..600 {
            let (now, heard) = (tick * TICK, tick * TICK / 100 * 99);
            follow.hear(heard, 90 * SECOND, &mut film, now);
            assert_eq!(film.place(now), 10 * SECOND + heard * factor / 100);
        }
    }
}

#[test]
fn a_film_waits_for_a_sound_that_starts_late() {
    let (mut film, mut follow) = (playing(Speed::Normal, 0), Follow::new(10 * SECOND, 0));
    for now in [TICK, 5 * TICK, 10 * TICK] {
        follow.hear(0, SECOND, &mut film, now);
        assert_eq!(film.place(now), 10 * SECOND, "at {now}");
    }
    follow.hear(TICK, SECOND, &mut film, 11 * TICK);
    assert_eq!(film.place(11 * TICK), 10 * SECOND + TICK);
}

#[test]
fn a_film_goes_on_without_a_sound_that_does_not_come() {
    let (mut film, mut follow) = (playing(Speed::Normal, 0), Follow::new(10 * SECOND, 0));
    follow.hear(0, SECOND, &mut film, PATIENCE);
    let left = PATIENCE + 1;
    follow.hear(0, SECOND, &mut film, left);
    assert_eq!(film.place(left + SECOND), 11 * SECOND + 1);
    // A pause does not bring it back to the place where the sound stopped.
    follow.go_on(left + SECOND);
    follow.hear(0, SECOND, &mut film, left + SECOND);
    assert_eq!(film.place(left + SECOND), 11 * SECOND + 1);
    // The sound goes on after all, and the film is where the sound is.
    follow.hear(TICK, SECOND, &mut film, left + 2 * SECOND);
    assert_eq!(film.place(left + 2 * SECOND), 10 * SECOND + TICK);
}

#[test]
fn a_film_that_lost_its_sound_knows_how_much_was_missed() {
    for (speed, missed) in [(Speed::Normal, 2 * SECOND), (Speed::Double, 2 * SECOND)] {
        let (mut film, mut follow) = (playing(speed, 0), Follow::new(10 * SECOND, 0));
        follow.hear(TICK, 9 * SECOND, &mut film, TICK);
        assert!(!follow.is_alone());
        follow.hear(TICK, 9 * SECOND, &mut film, TICK + PATIENCE + 1);
        assert!(follow.is_alone());
        // The film stood still while it waited, so a person has missed less than the clock says.
        let left = TICK + PATIENCE + 1;
        let now = follow.missed(&film, left + 2 * SECOND) - follow.missed(&film, left);
        assert_eq!(now, missed);
    }
}

#[test]
fn a_film_is_no_shorter_than_what_has_come() {
    let mut film = playing(Speed::Normal, 0);
    film.lengthen(90 * SECOND);
    assert_eq!(film.film().length, Some(100 * SECOND));
    film.lengthen(101 * SECOND);
    assert_eq!(film.film().length, Some(101 * SECOND));
    let mut live = Playing::new(Film::default());
    live.lengthen(SECOND);
    assert_eq!(live.film().length, None, "nobody knows how long it is");
}

#[test]
fn a_film_goes_on_when_all_of_its_sound_was_heard() {
    let (mut film, mut follow) = (playing(Speed::Normal, 0), Follow::new(10 * SECOND, 0));
    follow.hear(SECOND, SECOND, &mut film, SECOND);
    follow.hear(SECOND, SECOND, &mut film, 2 * SECOND);
    assert_eq!(film.place(2 * SECOND), 12 * SECOND);
    follow.hear(SECOND, 2 * SECOND, &mut film, 3 * SECOND);
    assert_eq!(
        film.place(3 * SECOND),
        13 * SECOND,
        "more of it comes too late"
    );
}

#[test]
fn a_pause_gives_the_sound_its_time_again() {
    let (mut film, mut follow) = (playing(Speed::Normal, 0), Follow::new(10 * SECOND, 0));
    follow.hear(SECOND, 9 * SECOND, &mut film, SECOND);
    film.pause(SECOND);
    film.play(50 * SECOND);
    follow.go_on(50 * SECOND);
    follow.hear(SECOND, 9 * SECOND, &mut film, 50 * SECOND + TICK);
    assert_eq!(film.place(50 * SECOND + TICK), 11 * SECOND);
}

#[test]
fn a_film_is_as_long_as_it_was_seen_to_be() {
    let mut film = Playing::new(Film::default());
    film.play(0);
    film.finish(7 * SECOND);
    assert_eq!(film.film().length, Some(7 * SECOND));
    assert_eq!(film.place(90 * SECOND), 7 * SECOND);
    assert!(film.is_over(7 * SECOND) && !film.is_playing(7 * SECOND));
    film.play(10 * SECOND);
    assert_eq!(film.place(11 * SECOND), SECOND, "it begins again");
}

#[test]
fn a_time_is_written_as_on_a_clock() {
    let times = [0, 9, 60, 754, 3_599, 3_600, 3_723, 360_000];
    let read = times.map(|seconds| clock(seconds * SECOND + SECOND - 1));
    let wanted = [
        "0:00",
        "0:09",
        "1:00",
        "12:34",
        "59:59",
        "1:00:00",
        "1:02:03",
        "100:00:00",
    ];
    assert_eq!(read, wanted);
}
