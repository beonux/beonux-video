// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stands in the place of a film: that there is none yet, or why it does not play.

use beonux_look::button::{self, Weight};
use beonux_texts::Language;
use gtk::prelude::*;

use crate::texts::Said;

/// A title, a line below it and a button to open a film.
#[derive(Clone, Debug)]
pub struct Message {
    /// All of it.
    pub all: gtk::Box,
    /// Opens a film.
    pub open: gtk::Button,
    title: gtk::Label,
    more: gtk::Label,
}

impl Message {
    /// With the words for `open` in this language.
    pub fn new(language: &Language) -> Self {
        let all = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .css_classes(["message"])
            .build();
        let line = |class| {
            gtk::Label::builder()
                .css_classes([class])
                .wrap(true)
                .justify(gtk::Justification::Center)
                .build()
        };
        let (title, more) = (line("title"), line("line"));
        // A long sentence takes two lines in the middle, and not one from edge to edge.
        more.set_max_width_chars(44);
        let open = button::words(&language.say("Open a film"), Weight::Main);
        open.set_halign(gtk::Align::Center);
        open.set_margin_top(8);
        all.append(&title);
        all.append(&more);
        all.append(&open);
        Self {
            all,
            open,
            title,
            more,
        }
    }

    /// Say this. Without words it goes away.
    pub fn say(&self, said: Option<Said>, language: &Language) {
        self.all.set_visible(said.is_some());
        if let Some((title, more)) = said {
            self.title.set_label(&language.say(title));
            self.more.set_label(&language.say(more));
        }
    }

    /// The title that is read, or will be when the window is there.
    pub fn title(&self) -> Option<String> {
        self.all.get_visible().then(|| self.title.label().into())
    }
}
