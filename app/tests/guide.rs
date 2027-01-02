// SPDX-License-Identifier: GPL-3.0-or-later
//! The French guide has the same parts as the English one, and calls everything by the words of the window.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

const ENGLISH: &str = include_str!("../../docs/USER-MANUAL.md");
const FRENCH: &str = include_str!("../../docs/USER-MANUAL.fr.md");
const TEXTS: &str = include_str!("../src/fr.txt");

/// What each line is: a title with its rank, a line of a table with its cells, a point, or words.
fn parts(text: &str) -> Vec<(char, usize)> {
    let lines = text.lines().filter(|line| !line.is_empty());
    let part = |line: &str| match line.chars().next() {
        Some('#') => ('#', line.chars().take_while(|&sign| sign == '#').count()),
        Some('|') => ('|', line.matches('|').count()),
        Some('-') => ('-', 1),
        _ => (' ', 0),
    };
    lines.map(part).collect()
}

/// A text with plain spaces and small letters, so that only its words count.
fn plain(text: &str) -> String {
    text.replace(['\u{a0}', '\u{202f}'], " ").to_lowercase()
}

#[test]
fn both_guides_have_the_same_parts() {
    assert_eq!(parts(ENGLISH), parts(FRENCH));
}

#[test]
fn the_french_guide_uses_the_words_of_the_window() {
    let guide = plain(FRENCH);
    let pairs = TEXTS.lines().filter(|line| !line.starts_with('#'));
    let pairs: Vec<_> = pairs.filter_map(|line| line.split_once(" = ")).collect();
    let marked = ENGLISH
        .split("**")
        .flat_map(|piece| piece.split(['|', '"', '\n']));
    let mut known = 0;
    for name in marked.map(|name| name.trim_start_matches('#').trim().trim_end_matches('.')) {
        let same = pairs
            .iter()
            .find(|(english, _)| english.trim_end_matches('.') == name);
        if let Some((_, french)) = same {
            known += 1;
            assert!(
                guide.contains(plain(french).trim_end_matches('.')),
                "{name}: {french}"
            );
        }
    }
    assert!(
        known > 3,
        "only {known} words of the window are in the guide"
    );
}

#[test]
fn a_french_sign_stays_with_its_word() {
    for (at, line) in FRENCH
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.starts_with("| :"))
    {
        let outside: String = line.split('`').step_by(2).collect();
        let is_loose = [" ?", " !", " :", " ;", " »", "« ", " %"]
            .iter()
            .any(|sign| outside.contains(sign));
        assert!(!is_loose, "line {}: {line}", at + 1);
    }
}

#[test]
fn every_font_size_is_a_golden_step() {
    const GOLDEN: [&str; 7] = ["11px", "13px", "18px", "21px", "29px", "34px", "55px"];
    let style = include_str!("../src/style.css");
    for piece in style.split("font-size:").skip(1) {
        let value = piece.split(';').next().unwrap_or("").trim();
        assert!(GOLDEN.contains(&value), "off-scale font-size: {value}");
    }
}
