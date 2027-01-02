// SPDX-License-Identifier: GPL-3.0-or-later
//! What the menu of Video Player holds: another film, the sounds and subtitles, the colours.

use beonux_texts::Language;
use beonux_video::Set;
use gtk::prelude::*;
use gtk::Orientation;

use crate::dress::choice;
use crate::top::Top;
use crate::tracks::Tracks;

/// The sets of colours for a film. It has no cover to take them from.
pub const SETS: [Set; 4] = [Set::Beonux, Set::Amber, Set::Paper, Set::Meadow];

/// The lines of the menu.
#[derive(Debug)]
pub struct Lines {
    /// Opens a film.
    pub open: gtk::Button,
    /// Opens the page with sounds and subtitles. It is there when there is something to choose.
    pub tracks: gtk::Button,
    /// Empties the list of places. It is there on the start page, when that shows some.
    pub forget: gtk::Button,
    /// Opens the user guide.
    pub guide: gtk::Button,
    /// Opens the window on the app itself.
    pub about: gtk::Button,
    /// Ends the app.
    pub quit: gtk::Button,
    /// Opens the page with the colours.
    pub colours: gtk::Button,
    /// One for each of [`SETS`].
    pub sets: Vec<gtk::ToggleButton>,
}

/// Fill the menu.
pub(super) fn fill(top: &Top, tracks: &Tracks, language: &Language) -> Lines {
    let menu = &top.menu;
    let open = language.say("Open a film");
    let open = menu.add_line("document-open-symbolic", &open, "Ctrl O");

    let name = language.say("Sound and subtitles");
    let page = gtk::Box::new(Orientation::Vertical, 0);
    let choices = menu.add_page("media-view-subtitles-symbolic", &name, &page);
    // One list for both places: it goes where it is opened.
    let list = tracks.list.clone();
    choices.connect_clicked(move |_| move_into(&list, &page));
    tracks
        .opener
        .bind_property("visible", &choices, "visible")
        .sync_create()
        .build();

    let page = gtk::Box::new(Orientation::Vertical, 0);
    let sets = SETS.map(|set| choice(set, &language.say(set.name())));
    sets.iter().for_each(|set| page.append(set));
    let name = language.say("Colours");
    let colours = menu.add_page("preferences-color-symbolic", &name, &page);
    let name = language.say("Forget where I stopped");
    let forget = menu.add_line("user-trash-symbolic", &name, "");
    forget.set_visible(false);
    let line = |symbol, name, keys| menu.add_line(symbol, &language.say(name), keys);
    menu.add_rule();
    let guide = line("help-browser-symbolic", "Video Player User Guide", "F1");
    let about = line("help-about-symbolic", "About Video Player", "");
    menu.add_rule();
    let quit = line("application-exit-symbolic", "Quit Video Player", "Ctrl Q");
    Lines {
        open,
        tracks: choices,
        forget,
        guide,
        about,
        quit,
        colours,
        sets: sets.into(),
    }
}

/// Take the list from where it is, and put it here.
pub(crate) fn move_into(list: &gtk::Box, place: &gtk::Box) {
    let old = list.parent().and_downcast::<gtk::Box>();
    old.inspect(|old| old.remove(list));
    place.append(list);
}
