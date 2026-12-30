// SPDX-License-Identifier: MIT OR Apache-2.0
//! Puts a set of colours on every window of the program.
//!
//! The style that all apps share gives its colours names. A set gives the same names other
//! values, so nothing in a window has to know about it.

use std::path::{Path, PathBuf};

use beonux_look::colours::{DUSK, PORCELAIN};
use beonux_video::tint::Colour;
use beonux_video::{Set, Tint};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};

/// The name of the action that chooses the colours, for a button in a menu.
pub const ACTION: &str = "app.colours";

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

/// The class of a set in the style, such as `amber`.
fn class(set: Set) -> String {
    set.name().to_lowercase().replace(' ', "-")
}

/// What stands in front of the name of each set: its page and its accent, side by side. Ours are
/// dark or light as the desktop is, so they show both pages. A sample never changes with what the
/// windows wear.
fn samples() -> String {
    let sample = |set: Set| {
        let own = || (DUSK.page.to_owned(), PORCELAIN.page.to_owned());
        let of = |tint: Tint| (written(tint.page), written(tint.accent));
        let (page, accent) = set.tint().map_or_else(own, of);
        let name = class(set);
        format!(
            ".sample.{name} {{ background: linear-gradient(90deg, {page} 50%, {accent} 50%); }}\n"
        )
    };
    Set::ALL.map(sample).concat()
}

/// A button for the menu that chooses this set. It is marked while the windows wear it.
#[must_use]
pub fn choice(set: Set, name: &str) -> gtk::ToggleButton {
    let sample = gtk::Box::builder()
        .css_classes(["sample", &class(set)])
        .valign(gtk::Align::Center)
        .build();
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.append(&sample);
    row.append(&gtk::Label::new(Some(name)));
    let button = gtk::ToggleButton::builder()
        .child(&row)
        .action_name(ACTION)
        .action_target(&set.name().to_variant())
        .build();
    button.update_property(&[gtk::accessible::Property::Label(name)]);
    button
}

/// Write down which set was chosen. Without a place for it, the choice holds until the end.
fn keep(file: &Path, set: Set) {
    let folder = file.parent().unwrap_or(file);
    let is_kept = std::fs::create_dir_all(folder).is_ok()
        && glib::file_set_contents(file, set.name().as_bytes()).is_ok();
    if !is_kept {
        eprintln!("the colours are not remembered: {}", file.display());
    }
}

/// Let a person choose the colours of every window of this program, and remember them in this
/// file.
pub fn offer(app: &gtk::Application, display: &gdk::Display, file: PathBuf) {
    let dress = Dress::new(display);
    let before = std::fs::read_to_string(&file).unwrap_or_default();
    let set = Set::named(before.trim());
    dress.wear(set.tint().as_ref());
    let kind = Some(glib::VariantTy::STRING);
    let state = set.name().to_variant();
    let action = gio::SimpleAction::new_stateful("colours", kind, &state);
    action.connect_activate(move |action, wanted| {
        let wanted = wanted.and_then(|name| name.str());
        wanted.map(Set::named).inspect(|&set| {
            dress.wear(set.tint().as_ref());
            action.set_state(&set.name().to_variant());
            keep(&file, set);
        });
    });
    app.add_action(&action);
}

impl Dress {
    /// Our own colours, until another set is worn.
    #[must_use]
    pub fn new(display: &gdk::Display) -> Self {
        let provider = gtk::CssProvider::new();
        // Above the style that all apps share, and below what a person has written.
        let level = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1;
        gtk::style_context_add_provider_for_display(display, &provider, level);
        let dress = Self { provider };
        dress.wear(None);
        dress
    }

    /// Wear this set, or our own colours.
    pub fn wear(&self, tint: Option<&Tint>) {
        self.provider.load_from_string(&(samples() + &sheet(tint)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use beonux_video::tint::from_hue;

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
    fn a_sample_shows_the_colours_of_its_set() {
        let samples = samples();
        assert!(samples.contains(".sample.amber { background: linear-gradient(90deg, #"));
        assert!(samples.contains(".sample.beonux { background: linear-gradient(90deg, #0D0D18"));
        assert_eq!(samples.lines().count(), Set::ALL.len());
    }

    #[test]
    fn our_own_colours_need_no_rules() {
        assert_eq!(sheet(None), "");
    }
}
