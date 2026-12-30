// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Beonux symbol is drawn by `beonux-look`. The icon of the desktop with the usual name for
//! it shows the mark of whoever made the icons, so nothing here may ask for that.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fs;
use std::path::Path;

fn files_with(word: &str, folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for file in fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        if path.is_dir() {
            found.extend(files_with(word, &path));
        } else if String::from_utf8_lossy(&fs::read(&path).unwrap()).contains(word) {
            found.push(path.display().to_string());
        }
    }
    found
}

#[test]
fn no_mark_of_the_desktop_is_shown() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let none: [&str; 0] = [];
    assert_eq!(files_with("start-here", &source), none);
    let button = files_with("use beonux_look::button", &source);
    assert!(!button.is_empty(), "it looks into the right folder");
}
