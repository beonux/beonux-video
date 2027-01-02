// SPDX-License-Identifier: MIT OR Apache-2.0
//! Subtitles as plain text.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_video::ask::Line;
use beonux_video::lines::{read_lines, read_text, without_marks, words_at};

/// These lines as `start end words`, in milliseconds.
fn written(lines: &[Line]) -> Vec<String> {
    let one = |line: &Line| {
        let [start, end] = [line.shown.start, line.shown.end].map(|time| time / 1_000_000);
        format!("{start} {end} {}", line.text.replace('\n', "|"))
    };
    lines.iter().map(one).collect()
}

#[test]
fn marks_go_and_the_words_stay() {
    for (text, plain) in [
        ("plain", "plain"),
        ("<i>Good</i> day", "Good day"),
        ("<font color=\"red\">Red</font>", "Red"),
        ("{\\an8}Above", "Above"),
        ("3 < 4 {so}", "3 < 4 {so}"),
        ("a<", "a<"),
        ("<i", "<i"),
        ("&lt;i&gt; &amp;lt; &quot;&apos;&#39;", "<i> &lt; \"''"),
        ("Été <b>à</b> Paris", "Été à Paris"),
    ] {
        assert_eq!(without_marks(text), plain, "{text}");
    }
    let far = format!("<a{}>", " ".repeat(300));
    assert_eq!(without_marks(&far), far, "no mark is so long");
}

#[test]
fn a_subtitle_file_is_read_in_the_order_of_its_times() {
    let file = "\u{feff}2\r\n00:01:02,500 --> 00:01:04,000 X1:40\r\n<i>Later</i>\r\nrow\r\n\r\n\
                1\r\n00:00:01,000 --> 00:00:02,000\r\nFirst\r\n\r\n3\r\n\
                00:01:10,000 --> 00:01:11,000\r\n<b></b>\r\n";
    assert_eq!(
        written(&read_lines(file)),
        ["1000 2000 First", "62500 64000 Later|row"]
    );
    let web = "WEBVTT\n\nNOTE nobody reads this\n\n00:03.250 --> 1:00:04.000 line:0\nWeb\n";
    assert_eq!(written(&read_lines(web)), ["3250 3604000 Web"]);
}

#[test]
fn times_that_cannot_be_begin_no_subtitle() {
    for times in [
        "00:00:02,000 --> 00:00:01,000",
        "00:00:01,000 --> 00:00:01,000",
        "00:00:01,000 -->",
        "00:00:01,000 --> later",
        "00:00:01 --> 00:00:02,000",
        "00:00:01,1000 --> 00:00:02,000",
        "00:00:-1,000 --> 00:00:02,000",
        "0:00:00:01,000 --> 00:00:02,000",
        "000000,000 --> 00:00:02,000",
        "::,000 --> 00:00:02,000",
        "00:00:01,000 -> 00:00:02,000",
    ] {
        assert!(read_lines(&format!("{times}\nWords")).is_empty(), "{times}");
    }
}

#[test]
fn an_old_file_keeps_its_accents() {
    assert_eq!(read_text("été".into()), "été");
    assert_eq!(read_text(vec![0xe9, b't', 0xe9]), "été");
}

#[test]
fn words_stand_from_their_first_moment_to_their_last() {
    let file = "0:01,000 --> 0:03,000\nOne\n\n0:02,000 --> 0:04,000\nTwo\n";
    let lines = read_lines(file);
    let at = |time: u64| words_at(&lines, time * 1_000_000);
    assert_eq!([at(999), at(4_000)], ["", ""]);
    assert_eq!([at(1_000), at(2_999)], ["One", "One\nTwo"]);
    assert_eq!([at(2_000), at(3_000)], ["One\nTwo", "Two"]);
}
