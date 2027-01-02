// SPDX-License-Identifier: MIT OR Apache-2.0
//! Pictures wait, and each is shown when it is due.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_video::Queue;

/// Pictures at 0, 40, 80, 120 and 160, named after their times.
fn queue() -> Queue<u64> {
    let mut queue = Queue::default();
    for time in [0, 40, 80, 120, 160] {
        assert!(queue.add(0, time, time), "somebody waits for the first one");
    }
    queue
}

#[test]
fn a_picture_is_shown_when_it_is_due() {
    let mut queue = queue();
    let shown = [0, 39, 40, 41, 80].map(|place| queue.take_due(place));
    assert_eq!(shown, [Some(0), None, Some(40), None, Some(80)]);
    assert!(!queue.add(0, 200, 200), "nobody waits for this one");
}

#[test]
fn a_slow_window_leaves_pictures_out() {
    let mut queue = queue();
    assert_eq!(
        (queue.take_due(0), queue.take_due(130)),
        (Some(0), Some(120))
    );
    assert_eq!(queue.take_due(130), None);
    assert_eq!(queue.take_due(1_000), Some(160));
}

#[test]
fn the_first_picture_after_a_jump_is_shown_at_once() {
    let mut queue = queue();
    assert_eq!((queue.turn(), queue.is_new()), (0, true));
    assert_eq!(queue.take_due(160), Some(160));
    assert!(!queue.is_new());
    queue.begin(1);
    assert_eq!((queue.turn(), queue.is_new()), (1, true));
    assert_eq!(queue.take_due(50), None);
    // The jump went to 50, and the first picture from there on is at 80.
    assert!(queue.add(1, 80, 80) && queue.add(1, 120, 120));
    assert_eq!((queue.take_due(50), queue.take_due(50)), (Some(80), None));
}

#[test]
fn what_belongs_to_an_old_turn_is_dropped() {
    let mut queue = queue();
    queue.begin(2);
    assert!(!queue.add(1, 40, 40) && !queue.end(1));
    assert_eq!((queue.take_due(500), queue.is_over()), (None, false));
}

#[test]
fn a_turn_is_over_when_its_last_picture_was_shown() {
    let mut queue = queue();
    queue.take_due(120);
    assert!(!queue.has_ended() && queue.end(0) && queue.has_ended());
    assert!(!queue.is_over(), "one picture still waits");
    assert_eq!(queue.take_due(160), Some(160));
    assert!(queue.is_over());
    queue.begin(1);
    assert!(!queue.has_ended() && !queue.is_over());
}
