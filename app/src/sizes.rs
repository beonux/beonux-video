// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every size in the style sheet is a golden step, or a sum of such steps that is written here.

use beonux_look::style::uneven;

use crate::top::{BUTTON, SPACE};
use crate::window::STYLE;

/// The sizes in the rule with this name, in their order.
fn sizes(rule: &str) -> Vec<i32> {
    let start = format!("\n{rule} {{");
    let rule = STYLE.split(&start).nth(1).expect("such a rule");
    let rule = rule.split('}').next().unwrap();
    let mut parts: Vec<&str> = rule.split("px").collect();
    parts.pop();
    let words = parts.into_iter().map(|part| part.rsplit([' ', ':']).next());
    words.map(|word| word.unwrap().parse().unwrap()).collect()
}

#[test]
fn every_size_is_a_golden_step() {
    // The least for a finger: 34 to see and 5 around it.
    let finger = 34 + 2 * 5;
    assert_eq!(BUTTON, finger);
    // The bar in one row is 55 high with its line of 1. The controls of 44 stand in 45, and what
    // is left goes above and below. Its ends are round, so each corner is half of the whole.
    let line = sizes(".floating")[0];
    let (inner, beside, corner) = (finger + 1, 4, (55 + 1) / 2);
    assert_eq!(line + beside + inner + beside + line, 55);
    // The steps after 89 are 144 and 233, and the menu is as wide as the last one.
    let golden = f64::midpoint(1.0, 5.0_f64.sqrt());
    let menu = ((89.0 * golden).round() * golden).round() as i32;
    // The shade is deep down to 55, behind the symbol, and gone after 55 more.
    let shade = 2 * 55;
    // The first page begins below the top edge.
    let edge = SPACE + BUTTON + SPACE;
    let sums = [inner, beside, corner, finger, finger, menu, shade, edge];
    assert_eq!(uneven(STYLE), sums.map(|sum| sum.to_string()));
    assert!(STYLE.matches("px").count() > 50, "the sheet is read");
}

#[test]
fn the_line_around_a_film_is_whole() {
    let line: i32 = sizes("button.film:focus-visible").iter().sum();
    let room = sizes(".start scrolledwindow > viewport > box");
    assert!(room.iter().all(|&room| line <= room), "{line} in {room:?}");
}

#[test]
fn the_picture_fades_above_the_words() {
    // The ground is whole where the first word begins.
    assert_eq!(sizes(".small"), [55, 55]);
}
