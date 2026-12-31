// SPDX-License-Identifier: MIT OR Apache-2.0
//! The decoder without its lock, step by step.

use std::sync::mpsc::channel;

use beonux_common::handover::words::Piece;
use beonux_common::handover::{Event, Held, Window};

use super::*;
use crate::support;

/// A decoder that is not locked in, with a film of the tests that is not opened yet.
fn decoder(name: &str) -> (Window, Decoder, Receiver<Call>) {
    let (window, out) = support::pair();
    let (tell, calls) = channel();
    let film = support::film(name);
    let decoder = Decoder::new(film, Choice::default(), out, tell);
    (window, decoder, calls)
}

/// The same, and the film is ready.
fn opened(name: &str) -> (Window, Decoder, Receiver<Call>) {
    let (mut window, mut decoder, calls) = decoder(name);
    decoder.open();
    while !decoder.ready {
        assert!(decoder.heed(&calls));
        // Nothing more would come, and the test would wait for ever.
        assert!(!decoder.failed, "{:?}", trouble_of(&mut window));
    }
    (window, decoder, calls)
}

/// The trouble that the window hears of.
fn trouble_of(window: &mut Window) -> Trouble {
    let (about, value) = support::next_note(window);
    assert_eq!(about, TROUBLE);
    Trouble::from_number(value)
}

#[test]
fn a_film_without_a_way_out_is_empty() {
    let (mut window, mut decoder, _calls) = decoder("silent-wide.mp4");
    decoder.settle();
    decoder.look();
    assert!(!decoder.failed, "no film is open");
    decoder.open();
    decoder.begin();
    assert!(!decoder.ready, "nothing came out yet");
    decoder.settle();
    assert_eq!(trouble_of(&mut window), Trouble::Empty);
    decoder.fail(Trouble::Broken);
    decoder.out.reader.end(0).unwrap();
    assert!(
        matches!(window.hear().unwrap(), Event::End),
        "it says why once"
    );
}

#[test]
fn a_folder_is_no_film() {
    let (mut window, mut decoder, _calls) = decoder("");
    decoder.open();
    assert!(decoder.way.is_none());
    assert_eq!(trouble_of(&mut window), Trouble::Broken);
}

#[test]
fn a_film_without_sound_is_no_song() {
    let (mut window, mut decoder, calls) = decoder("silent-wide.mp4");
    decoder.choice.is_song = true;
    decoder.open();
    while !decoder.failed {
        assert!(decoder.heed(&calls));
    }
    assert_eq!(trouble_of(&mut window), Trouble::Empty);
}

#[test]
fn a_film_plays_with_the_way_out_that_it_has() {
    let (mut window, mut decoder, calls) = decoder("h264.mp4");
    decoder.open();
    while decoder.way.as_ref().unwrap().sinks().0 == 0 {
        std::thread::yield_now();
    }
    decoder.settle();
    assert!(decoder.ready && !decoder.failed);
    drop(calls);
    while !matches!(window.hear().unwrap(), Event::End) {}
}

#[test]
fn a_film_is_told_again_when_its_pictures_come_late() {
    let (mut window, mut decoder, _calls) = opened("h264.mp4");
    let is_told = |held: &Held| matches!(held.piece(), Piece::Bytes(_));
    // The window reads all the time. The decoder waits for a free place when it does not.
    let told = std::thread::spawn(move || {
        let all = std::iter::from_fn(|| match window.hear().unwrap() {
            Event::End => None,
            event => Some(matches!(event, Event::Piece(held, _) if is_told(&held))),
        });
        all.filter(|is_told| *is_told).count()
    });
    // As if only the sound had been there at first.
    decoder.told = Some(false);
    for _ in 0..3 {
        decoder.hear(News::Begun);
    }
    let told = told.join().unwrap();
    assert_eq!(told, 2, "once at the start, and once with its size");
}

#[test]
fn what_a_closed_way_says_does_not_count() {
    let (mut window, mut decoder, _) = decoder("silent-wide.mp4");
    let (tell, calls) = channel();
    let old = Call::News(0, News::Failed(Trouble::Protected));
    let no_subtitles = Call::Wish(0, Wish::Subtitles(None));
    for call in [old, no_subtitles, Call::Late, Call::Late, Call::Gone] {
        tell.send(call).unwrap();
    }
    decoder.serve(&calls);
    // The film was given no time to open, and nothing was wrong with it.
    assert_eq!(trouble_of(&mut window), Trouble::Empty);
}

#[test]
fn a_ready_film_is_looked_after() {
    let (window, mut decoder, _) = opened("silent-wide.mp4");
    let (tell, calls) = channel();
    decoder.until = None;
    for call in [Call::Late, Call::Gone] {
        tell.send(call).unwrap();
    }
    // As `serve` does, without opening the film again.
    while decoder.heed(&calls) {}
    let is_over = decoder.way.as_ref().unwrap().is_over(0);
    assert!(is_over || decoder.until.is_some());
    // On a slow computer the film waits for a free place by now, and only this ends that.
    drop(window);
}

#[test]
fn a_film_begins_in_the_turn_of_a_jump_to_its_start() {
    let (mut window, mut decoder, calls) = decoder("silent-wide.mp4");
    decoder.open();
    // A person goes back to the start before the first picture is there.
    let (about, place) = Wish::Jump(0).note();
    let turn = window.remote().new_turn(about, place).unwrap();
    decoder.follow(turn, Wish::Jump(0));
    while !decoder.ready {
        assert!(decoder.heed(&calls));
        assert!(!decoder.failed, "{:?}", trouble_of(&mut window));
    }
    let ends = std::thread::spawn(move || while !matches!(window.hear().unwrap(), Event::End) {});
    let limit = Instant::now() + PATIENCE;
    while !ends.is_finished() && Instant::now() < limit {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(ends.is_finished(), "the window waits for ever");
}

#[test]
fn a_film_that_does_not_move_any_more_is_broken() {
    let (mut window, mut decoder, _calls) = opened("silent-wide.mp4");
    // The window takes what comes, or a film on a slow computer would wait for it here.
    let hears = std::thread::spawn(move || trouble_of(&mut window));
    // Nobody lets anything out, so the film stands still.
    decoder.way.as_ref().unwrap().halt();
    while !decoder.failed {
        decoder.look();
    }
    assert_eq!(decoder.until, None);
    assert_eq!(hears.join().unwrap(), Trouble::Broken);
}

#[test]
fn a_computer_that_stood_still_does_not_break_a_film() {
    let (mut window, mut decoder, _calls) = opened("silent-wide.mp4");
    let hears = std::thread::spawn(move || trouble_of(&mut window));
    decoder.way.as_ref().unwrap().halt();
    for _ in 0..=2 * LOOKS {
        decoder.until = Some(Instant::now() - 2 * HELD_UP);
        decoder.look();
        assert!(!decoder.failed, "the look came late");
    }
    let looks = (1..).find(|_| {
        decoder.look();
        decoder.failed
    });
    assert_eq!(looks, Some(LOOKS), "now each look is in time");
    assert_eq!(hears.join().unwrap(), Trouble::Broken);
}

#[test]
fn after_the_end_no_trouble_is_told() {
    let (mut window, mut decoder, _calls) = opened("silent-wide.mp4");
    while !matches!(window.hear().unwrap(), Event::End) {}
    decoder.fail(Trouble::Broken);
    decoder.out.reader.end(0).unwrap();
    assert!(matches!(window.hear().unwrap(), Event::End));
    assert!(decoder.failed, "a jump opens the film again");
}

/// GStreamer tells the end of a stream once. Here it does so while the film still waits for a
/// second stream, which then never comes.
#[test]
fn an_end_that_nobody_heard_is_told_later() {
    let (mut window, mut decoder, _calls) = opened("silent-wide.mp4");
    decoder.way.as_ref().unwrap().turns().expect(2);
    // The window takes what comes, and says when it is the end.
    let told = std::thread::spawn(
        move || {
            while !matches!(window.hear().unwrap(), Event::End) {}
        },
    );
    while !decoder
        .way
        .as_ref()
        .unwrap()
        .is_stuck(0, &mut decoder.moved)
    {
        std::thread::sleep(Duration::from_millis(100));
    }
    decoder.way.as_ref().unwrap().turns().expect(1);
    decoder.look();
    assert_eq!((decoder.until, decoder.failed), (None, false));
    told.join().unwrap();
}

#[test]
fn a_film_at_its_end_is_not_watched() {
    let (mut window, mut decoder, _calls) = opened("silent-wide.mp4");
    while !matches!(window.hear().unwrap(), Event::End) {}
    decoder.look();
    assert_eq!((decoder.until, decoder.failed), (None, false));
    decoder.follow(1, Wish::Jump(0));
    assert!(decoder.until.is_some(), "it plays again");
}
