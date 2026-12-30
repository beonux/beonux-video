// SPDX-License-Identifier: MIT OR Apache-2.0
//! Puts a set of colours on every window of the program.
//!
//! The style that all apps share gives its colours names. A set gives the same names other
//! values, so nothing in a window has to know about it.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use beonux_look::colours::{DUSK, PORCELAIN};
use beonux_video::tint::{from_picture, Colour};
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

/// What takes something away has our own red, dark or light as the set is.
fn danger(tint: &Tint) -> &'static str {
    if tint.is_dark() {
        DUSK.danger
    } else {
        PORCELAIN.danger
    }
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
        ("danger", danger(tint).to_owned()),
        ("edge", written(tint.edge)),
        ("rim", format!("rgba({red},{green},{blue},.18)")),
        // The brand allows this white and this black only.
        (
            "symbol",
            if tint.is_dark() { "#FFFFFF" } else { "#14131A" }.to_owned(),
        ),
    ];
    let lines = names.map(|(name, value)| format!("  --bx-{name}: {value};\n"));
    // Video Player keeps its small player dark, and only another dark set changes that.
    let who = if tint.is_dark() {
        "window.beonux, window.beonux .small"
    } else {
        "window.beonux"
    };
    format!("{who} {{\n{}}}\n", lines.concat())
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

/// The choice of a person for the colours of every window of the program.
#[derive(Debug)]
pub struct Offer {
    dress: Dress,
    /// Holds the choice, and hears of another one.
    action: gio::SimpleAction,
    /// The points of the cover that plays, for the set that takes its colours from there.
    cover: RefCell<Vec<Colour>>,
    /// Says whether the desktop is dark. Some desktops do not say it.
    desktop: Option<gio::Settings>,
}

/// Let a person choose the colours of every window of this program, and remember them in this
/// file. This lasts as long as what it returns.
#[must_use]
pub fn offer(app: &gtk::Application, display: &gdk::Display, file: PathBuf) -> Rc<Offer> {
    let before = std::fs::read_to_string(&file).unwrap_or_default();
    let state = Set::named(before.trim()).name().to_variant();
    let offer = Rc::new(Offer {
        dress: Dress::new(display),
        action: gio::SimpleAction::new_stateful("colours", Some(glib::VariantTy::STRING), &state),
        cover: RefCell::default(),
        desktop: desktop(),
    });
    offer.wear();
    let own = Rc::downgrade(&offer);
    offer.action.connect_activate(move |action, wanted| {
        let wanted = wanted.and_then(|name| name.str());
        wanted.map(Set::named).inspect(|&set| {
            action.set_state(&set.name().to_variant());
            keep(&file, set);
        });
        own.upgrade().inspect(|offer| offer.wear());
    });
    let own = Rc::downgrade(&offer);
    offer.desktop.iter().for_each(|desktop| {
        let own = own.clone();
        desktop.connect_changed(Some(SCHEME), move |_, _| {
            own.upgrade().inspect(|offer| offer.wear());
        });
    });
    app.add_action(&offer.action);
    offer
}

/// The setting of the desktop that is dark or light, and the interface that has it.
const SCHEME: &str = "color-scheme";
const LOOK: &str = "org.gnome.desktop.interface";

fn desktop() -> Option<gio::Settings> {
    let schemas = gio::SettingsSchemaSource::default();
    let schema = schemas.and_then(|schemas| schemas.lookup(LOOK, true));
    let schema = schema.filter(|schema| schema.has_key(SCHEME));
    schema.map(|_| gio::Settings::new(LOOK))
}

impl Offer {
    /// The set that a person chose.
    #[must_use]
    pub fn set(&self) -> Set {
        let state = self.action.state();
        Set::named(
            state
                .as_ref()
                .and_then(|name| name.str())
                .unwrap_or_default(),
        )
    }

    /// This cover plays now. Without points there is none, and the windows wear our own colours.
    pub fn show_cover(&self, points: Vec<Colour>) {
        self.cover.replace(points);
        if self.set() == Set::Cover {
            self.wear();
        }
    }

    fn wear(&self) {
        let set = self.set();
        let tint = if set == Set::Cover {
            // The shared style is dark as well when a desktop does not say what it wants.
            let is_dark = |desktop: &gio::Settings| desktop.string(SCHEME) == "prefer-dark";
            let is_dark = self.desktop.as_ref().is_none_or(is_dark);
            from_picture(self.cover.borrow().iter().copied(), is_dark)
        } else {
            set.tint()
        };
        self.dress.wear(tint.as_ref());
    }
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
    use beonux_video::tint::{contrast, from_hue};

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
    fn our_red_can_be_read_with_every_set() {
        let hues = (0..360).map(|step| f64::from(step).to_radians());
        let covers = hues.flat_map(|hue| [true, false].map(|is_dark| from_hue(hue, is_dark)));
        for tint in covers.chain(Set::ALL.into_iter().filter_map(Set::tint)) {
            let red = u32::from_str_radix(&danger(&tint)[1..], 16).unwrap();
            let [_, red @ ..] = red.to_be_bytes();
            for ground in [tint.page, tint.card, tint.raised] {
                assert!(contrast(red, ground) >= 7.0, "{tint:?}");
            }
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
    fn the_small_player_over_a_film_has_our_dark_colours() {
        let rule = crate::window::STYLE.split("window.beonux .small {").nth(1);
        let rule = rule.unwrap().split('}').next().unwrap();
        let lines: Vec<_> = rule
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        let dusk = DUSK.sheet();
        assert_eq!(lines.len(), 8);
        for line in lines {
            assert!(dusk.contains(line), "{line}");
        }
    }

    #[test]
    fn our_own_colours_need_no_rules() {
        assert_eq!(sheet(None), "");
    }
}
