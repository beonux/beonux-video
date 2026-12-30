// SPDX-License-Identifier: MIT OR Apache-2.0
//! Subtitles as plain text: without marks, from a file beside the film, and which of them stand
//! under the film now.

use std::ops::Range;

use crate::ask::Line;
use crate::film::{Time, SECOND};

/// No mark is longer than this, in bytes.
const MARK: usize = 200;
/// How a text writes signs that begin a mark. The first one is made last from the others.
const SIGNS: [(&str, &str); 6] = [
    ("&lt;", "<"),
    ("&gt;", ">"),
    ("&quot;", "\""),
    ("&apos;", "'"),
    ("&#39;", "'"),
    ("&amp;", "&"),
];

/// These words without their marks, such as `<i>`, `{\an8}` and `&amp;`.
#[must_use]
pub fn without_marks(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(['<', '{']) {
        let (before, mark) = rest.split_at(start);
        plain.push_str(before);
        let length = length(mark).unwrap_or_else(|| {
            plain.push_str(&mark[..1]);
            1
        });
        rest = &mark[length..];
    }
    plain.push_str(rest);
    SIGNS
        .iter()
        .fold(plain, |text, (name, sign)| text.replace(name, sign))
}

/// The length of the mark at the beginning of this text. Nothing when it is a sign of the text.
fn length(mark: &str) -> Option<usize> {
    let inner = &mark.as_bytes()[1..];
    let first = *inner.first()?;
    let (is_mark, close) = if mark.starts_with('<') {
        (first.is_ascii_alphabetic() || first == b'/', b'>')
    } else {
        (first == b'\\', b'}')
    };
    let end = inner.iter().take(MARK).position(|&sign| sign == close);
    end.filter(|_| is_mark).map(|end| end + 2)
}

/// The text of a file: UTF-8, or else the old writing of western Europe.
#[must_use]
pub fn read_text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(|other| {
        let bytes = other.into_bytes();
        bytes.into_iter().map(char::from).collect()
    })
}

/// The subtitles of an `.srt` or `.vtt` file, in the order of their times. Whatever is no
/// subtitle is left out.
#[must_use]
pub fn read_lines(text: &str) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    let mut is_inside = false;
    for row in text.lines() {
        if let Some(shown) = read_times(row) {
            let text = String::new();
            lines.push(Line { shown, text });
            is_inside = true;
        } else {
            is_inside &= !row.trim().is_empty();
            let line = lines.last_mut().filter(|_| is_inside);
            line.into_iter()
                .for_each(|line| line.text.extend([row, "\n"]));
        }
    }
    for line in &mut lines {
        line.text = without_marks(&line.text).trim().to_owned();
    }
    lines.retain(|line| !line.text.is_empty());
    lines.sort_by_key(|line| line.shown.start);
    lines
}

/// A row such as `00:01:02,500 --> 00:01:04,000`.
fn read_times(row: &str) -> Option<Range<Time>> {
    let (start, end) = row.split_once("-->")?;
    let start = read_time(start.trim())?;
    // Behind the end a file may say where on the screen the words stand.
    let end = read_time(end.split_whitespace().next()?)?;
    (start < end).then_some(start..end)
}

/// A time such as `1:02:03,500` or `02:03.500`.
fn read_time(text: &str) -> Option<Time> {
    let (clock, parts) = text.split_once([',', '.'])?;
    let mut clock = clock.splitn(3, ':');
    let seconds = clock.try_fold(0, |all, part| Some(all * 60 + number(part)?))?;
    let parts = number(parts).filter(|&parts| parts < 1_000)?;
    Some(seconds * SECOND + parts * (SECOND / 1_000))
}

/// A number of at most five digits.
fn number(text: &str) -> Option<Time> {
    let is_number = text.len() <= 5 && text.bytes().all(|sign| sign.is_ascii_digit());
    text.parse().ok().filter(|_| is_number)
}

/// The words that stand under the film at this place. `lines` are in the order of their times.
#[must_use]
pub fn words_at(lines: &[Line], place: Time) -> String {
    let begun = lines.partition_point(|line| line.shown.start <= place);
    let shown = lines[..begun].iter().filter(|line| line.shown.end > place);
    let words: Vec<&str> = shown.map(|line| line.text.as_str()).collect();
    words.join("\n")
}
