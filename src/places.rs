// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a person stopped in a film, so that it goes on from there.
//!
//! A film is known by its [`Mark`]: its size, and a sum of its first and its last part. So it is
//! found again under another name and in another folder, and the list says neither to anybody.

use std::fmt::Write;

use crate::film::{Time, SECOND};

/// So many films are remembered. The one that was seen longest ago goes first.
pub const MOST: usize = 100;
/// So many bytes at the beginning and at the end of a file go into its mark.
pub const PART: usize = 64 * 1024;

const MINUTE: Time = 60 * SECOND;
/// A film that is shorter begins from its beginning each time.
const SHORT: Time = 5 * MINUTE;

/// What a film is known by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    size: u64,
    sum: u64,
}

impl Mark {
    /// The mark of a file of this size that begins and ends with these bytes, see [`PART`].
    #[must_use]
    pub fn new(size: u64, first: &[u8], last: &[u8]) -> Self {
        // FNV-1a. It keeps films apart, and is no protection against a film made to look alike.
        let sum = first
            .iter()
            .chain(last)
            .fold(0xcbf2_9ce4_8422_2325, |sum: u64, &byte| {
                (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            });
        Self { size, sum }
    }

    /// How many bytes the file has. Only a file of this size can be the film.
    #[must_use]
    pub fn size(self) -> u64 {
        self.size
    }
}

/// Films and where a person stopped in them. The one that was seen last comes first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places(Vec<(Mark, Time)>);

impl Places {
    /// Read what [`Places::to_text`] has written. A line that says nothing is left out.
    #[must_use]
    pub fn read(text: &str) -> Self {
        let mut places = Self::default();
        for (mark, place) in text.lines().filter_map(entry) {
            if places.0.len() < MOST && places.place(mark).is_none() {
                places.0.push((mark, place));
            }
        }
        places
    }

    /// One line for each film: the size, the sum and the place.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for (Mark { size, sum }, place) in &self.0 {
            writeln!(text, "{size} {sum:016x} {place}").expect("a text takes everything");
        }
        text
    }

    /// Where a person stopped in this film.
    #[must_use]
    pub fn place(&self, mark: Mark) -> Option<Time> {
        let entry = self.0.iter().find(|(other, _)| *other == mark);
        entry.map(|&(_, place)| place)
    }

    /// The films, the last one first.
    pub fn marks(&self) -> impl Iterator<Item = Mark> + '_ {
        self.0.iter().map(|&(mark, _)| mark)
    }

    /// A person stopped here. A film that has hardly begun, or is almost over, is forgotten: it
    /// begins from its beginning.
    pub fn note(&mut self, mark: Mark, place: Time, length: Option<Time>) {
        self.0.retain(|(other, _)| *other != mark);
        if is_between(place, length) {
            self.0.insert(0, (mark, place));
            self.0.truncate(MOST);
        }
    }
}

fn entry(line: &str) -> Option<(Mark, Time)> {
    let mut words = line.split(' ');
    let size = words.next()?.parse().ok()?;
    let sum = u64::from_str_radix(words.next()?, 16).ok()?;
    let place = words.next()?.parse().ok()?;
    words
        .next()
        .is_none()
        .then_some((Mark { size, sum }, place))
}

/// Whether a person who stops here wants to go on from here. The names at the end of a film take
/// up to a twentieth of it, and five minutes at most.
fn is_between(place: Time, length: Option<Time>) -> bool {
    let is_before_the_end = length.is_none_or(|length| {
        let names = (length / 20).min(5 * MINUTE);
        length >= SHORT && place < length - names
    });
    place >= MINUTE && is_before_the_end
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: Time = 60 * MINUTE;

    fn mark(number: u64) -> Mark {
        Mark::new(number, b"first", b"last")
    }

    #[test]
    fn a_mark_says_which_film_it_is() {
        let film = Mark::new(9, b"abc", b"xyz");
        assert_eq!(film, Mark::new(9, b"abc", b"xyz"));
        for other in [
            Mark::new(8, b"abc", b"xyz"),
            Mark::new(9, b"abd", b"xyz"),
            Mark::new(9, b"abc", b"xya"),
        ] {
            assert_ne!(film, other);
        }
        assert_eq!(film.size(), 9);
        // The value that the authors of the sum give for "foobar".
        assert_eq!(Mark::new(0, b"foo", b"bar").sum, 0x8594_4171_f739_67e8);
    }

    #[test]
    fn a_film_goes_on_where_it_stopped() {
        let mut places = Places::default();
        places.note(mark(1), 20 * MINUTE, Some(2 * HOUR));
        places.note(mark(2), 3 * MINUTE, None);
        places.note(mark(1), 40 * MINUTE, Some(2 * HOUR));
        assert_eq!(places.place(mark(1)), Some(40 * MINUTE));
        assert_eq!(places.place(mark(2)), Some(3 * MINUTE));
        assert_eq!(places.place(mark(3)), None);
        assert_eq!(places.marks().collect::<Vec<_>>(), [mark(1), mark(2)]);
        assert_eq!(Places::read(&places.to_text()), places);
    }

    #[test]
    fn a_film_that_is_over_begins_again() {
        for (place, length, is_kept) in [
            (MINUTE - 1, Some(2 * HOUR), false),
            (MINUTE, Some(2 * HOUR), true),
            (2 * HOUR - 5 * MINUTE - 1, Some(2 * HOUR), true),
            (2 * HOUR - 5 * MINUTE, Some(2 * HOUR), false),
            (19 * MINUTE, Some(20 * MINUTE), false),
            (19 * MINUTE - 1, Some(20 * MINUTE), true),
            (2 * MINUTE, Some(SHORT), true),
            (2 * MINUTE, Some(SHORT - 1), false),
            (Time::MAX, Some(0), false),
            (Time::MAX, None, true),
        ] {
            let mut places = Places::default();
            places.note(mark(1), 2 * MINUTE, None);
            places.note(mark(1), place, length);
            let kept = is_kept.then_some(place);
            assert_eq!(places.place(mark(1)), kept, "{place} {length:?}");
        }
    }

    #[test]
    fn the_list_has_a_hundred_films_at_most() {
        let mut places = Places::default();
        (0..150).for_each(|number| places.note(mark(number), HOUR, None));
        assert_eq!(places.marks().count(), MOST);
        assert_eq!(places.place(mark(49)), None);
        assert_eq!(places.place(mark(50)), Some(HOUR));
        let twice = places.to_text() + "7 7 7\n" + &places.to_text();
        assert_eq!(Places::read(&twice), places);
    }

    #[test]
    fn a_damaged_line_is_left_out() {
        let text = "9 ff 60\n\n9\n9 ff\n9 ff x\n9 xx 60\n-9 ff 60\n8 ff 60 1\n7 0f 70\n9 ff 80";
        let places = Places::read(text);
        assert_eq!(
            places.to_text(),
            "9 00000000000000ff 60\n7 000000000000000f 70\n"
        );
    }
}
