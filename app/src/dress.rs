// SPDX-License-Identifier: MIT OR Apache-2.0
//! Puts a set of colours on every window of the program.
//!
//! The style that all apps share gives its colours names. A set gives the same names other
//! values, so nothing in a window has to know about it.

use beonux_video::tint::Colour;
use beonux_video::Tint;
use gtk::gdk;

/// The colours that the windows wear.
#[derive(Clone, Debug)]
pub struct Dress {
    provider: gtk::CssProvider,
}

/// A colour as CSS writes it.
fn written([red, green, blue]: Colour) -> String {
    format!("#{red:02X}{green:02X}{blue:02X}")
}

/// The rules for this set, or none for our own colours.
#[must_use]
pub fn sheet(tint: Option<&Tint>) -> String {
    let Some(tint) = tint else {
        return String::new();
    };
    let [red, green, blue] = tint.text;
    let names = [
        ("page", written(tint.page)),
        ("card", written(tint.card)),
        ("raised", written(tint.raised)),
        ("text", written(tint.text)),
        ("quiet", written(tint.quiet)),
        ("accent", written(tint.accent)),
        ("ink", written(tint.ink)),
        ("edge", written(tint.edge)),
        ("rim", format!("rgba({red},{green},{blue},.18)")),
        // The brand allows this white and this black only.
        (
            "symbol",
            if tint.is_dark() { "#FFFFFF" } else { "#14131A" }.to_owned(),
        ),
    ];
    let lines = names.map(|(name, value)| format!("  --bx-{name}: {value};\n"));
    format!("window.beonux {{\n{}}}\n", lines.concat())
}

impl Dress {
    /// Our own colours, until another set is worn.
    #[must_use]
    pub fn new(display: &gdk::Display) -> Self {
        let provider = gtk::CssProvider::new();
        // Above the style that all apps share, and below what a person has written.
        let level = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1;
        gtk::style_context_add_provider_for_display(display, &provider, level);
        Self { provider }
    }

    /// Wear this set, or our own colours.
    pub fn wear(&self, tint: Option<&Tint>) {
        self.provider.load_from_string(&sheet(tint));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use beonux_look::colours::DUSK;
    use beonux_video::tint::from_hue;
    use beonux_video::Set;

    /// The names of the colours in a sheet.
    fn names(sheet: &str) -> Vec<&str> {
        let names = sheet.split("--bx-").skip(1);
        names.filter_map(|rest| rest.split(':').next()).collect()
    }

    #[test]
    fn a_set_gives_every_shared_colour_a_value() {
        let amber = Set::Amber.tint().unwrap();
        let sheet = sheet(Some(&amber));
        assert_eq!(names(&sheet), names(&DUSK.sheet()));
        assert!(sheet.contains("--bx-accent: #FFB02E;"), "{sheet}");
        assert!(sheet.contains("--bx-rim: rgba(255,255,255,.18);"));
    }

    #[test]
    fn our_symbol_is_only_white_or_black() {
        for (tint, symbol) in [
            (Set::Meadow.tint().unwrap(), "#FFFFFF"),
            (Set::Paper.tint().unwrap(), "#14131A"),
            (from_hue(1.0, true), "#FFFFFF"),
            (from_hue(1.0, false), "#14131A"),
        ] {
            assert!(sheet(Some(&tint)).contains(&format!("--bx-symbol: {symbol};")));
        }
    }

    #[test]
    fn our_own_colours_need_no_rules() {
        assert_eq!(sheet(None), "");
    }
}
