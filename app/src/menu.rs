// SPDX-License-Identifier: GPL-3.0-or-later
//! The menu behind the Beonux symbol: one list, and pages that a line of it opens.

use beonux_look::button;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{Align, Orientation};

use crate::list::{room_below, MOST};

/// The first page.
const FIRST: &str = "first";

/// The menu, and the button that opens it.
#[derive(Clone, Debug)]
pub struct Menu {
    /// The Beonux symbol. F10 presses it as well.
    pub opener: gtk::MenuButton,
    popover: gtk::Popover,
    pages: gtk::Stack,
    first: gtk::Box,
    lines: gtk::ScrolledWindow,
}

/// A line with a symbol in front, and a hint or an arrow at its end.
fn line(symbol: &str, name: &str, end: Option<gtk::Widget>) -> gtk::Button {
    filled(gtk::Button::new(), symbol, name, end)
}

fn filled<B: IsA<gtk::Button>>(line: B, symbol: &str, name: &str, end: Option<gtk::Widget>) -> B {
    let row = gtk::Box::new(Orientation::Horizontal, 8);
    row.append(&gtk::Image::from_icon_name(beonux_look::symbol::known(
        symbol,
    )));
    let label = gtk::Label::builder()
        .label(name)
        .xalign(0.0)
        .hexpand(true)
        .build();
    row.append(&label);
    end.inspect(|end| row.append(end));
    line.as_ref().set_child(Some(&row));
    line.as_ref().update_property(&[Property::Label(name)]);
    line
}

fn list() -> gtk::Box {
    gtk::Box::new(Orientation::Vertical, 0)
}

impl Menu {
    /// An empty menu with this name.
    #[must_use]
    pub fn new(name: &str) -> Self {
        let first = list();
        let pages = gtk::Stack::builder().vhomogeneous(false).build();
        pages.add_named(&first, Some(FIRST));
        let lines = gtk::ScrolledWindow::builder()
            .child(&pages)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .propagate_natural_width(true)
            .max_content_height(MOST)
            .build();
        let popover = gtk::Popover::builder()
            .child(&lines)
            .has_arrow(false)
            .halign(Align::Start)
            .css_classes(["lines", "menu"])
            .build();
        // It begins with the first page each time.
        let own = pages.downgrade();
        popover.connect_closed(move |_| {
            own.upgrade()
                .inspect(|pages| pages.set_visible_child_name(FIRST));
        });
        Self {
            opener: button::menu(name, &popover),
            popover,
            pages,
            first,
            lines,
        }
    }

    /// A line that does something, and closes the menu. `keys` are those that do the same.
    pub fn add_line(&self, symbol: &str, name: &str, keys: &str) -> gtk::Button {
        let hint = gtk::Label::builder()
            .label(keys)
            .css_classes(["quiet"])
            .build();
        let line = line(symbol, name, Some(hint.upcast()));
        let popover = self.popover.downgrade();
        line.connect_clicked(move |_| {
            popover.upgrade().inspect(gtk::Popover::popdown);
        });
        self.first.append(&line);
        line
    }

    /// A line that is on or off. The menu stays, so that a person sees it.
    pub fn add_switch(&self, symbol: &str, name: &str) -> gtk::ToggleButton {
        let line = filled(gtk::ToggleButton::new(), symbol, name, None);
        self.first.append(&line);
        line
    }

    /// A line that says at its end how something stands. The menu stays, as a press changes it.
    pub fn add_state(&self, symbol: &str, name: &str) -> (gtk::Button, gtk::Label) {
        let state = gtk::Label::builder().css_classes(["quiet"]).build();
        let line = line(symbol, name, Some(state.clone().upcast()));
        self.first.append(&line);
        (line, state)
    }

    /// What comes next is of another kind.
    pub fn add_rule(&self) -> gtk::Separator {
        let rule = gtk::Separator::new(Orientation::Horizontal);
        self.first.append(&rule);
        rule
    }

    /// The last lines, as in every Beonux app: the user guide, the window on the app, and the way out. Each word
    /// is in the language of the person.
    pub fn add_end(&self, guide: &str, about: &str, quit: &str) -> [gtk::Button; 3] {
        self.add_rule();
        let guide = self.add_line("help-browser-symbolic", guide, "F1");
        let about = self.add_line("help-about-symbolic", about, "");
        self.add_rule();
        let quit = self.add_line("application-exit-symbolic", quit, "Ctrl Q");
        [guide, about, quit]
    }

    /// A line that opens a page with these choices. On the page a line with its name leads back.
    pub fn add_page(
        &self,
        symbol: &str,
        name: &str,
        choices: &impl IsA<gtk::Widget>,
    ) -> gtk::Button {
        let arrow = gtk::Image::from_icon_name("go-next-symbolic");
        let opener = line(symbol, name, Some(arrow.upcast()));
        let back = line("go-previous-symbolic", name, None);
        back.add_css_class("back");
        let page = list();
        page.append(&back);
        page.append(choices);
        self.pages.add_named(&page, Some(name));
        for (button, wanted) in [(&opener, name), (&back, FIRST)] {
            let (pages, wanted) = (self.pages.downgrade(), wanted.to_owned());
            button.connect_clicked(move |_| {
                pages
                    .upgrade()
                    .inspect(|pages| pages.set_visible_child_name(&wanted));
            });
        }
        // The keys go on from there, so that Escape and the arrows still reach the menu.
        let first = back.downgrade();
        opener.connect_clicked(move |_| {
            first.upgrade().inspect(|first| {
                first.grab_focus();
            });
        });
        self.first.append(&opener);
        opener
    }

    /// The name of the page that is open, or `first`.
    #[must_use]
    pub fn page(&self) -> String {
        let page = self.pages.visible_child_name();
        page.map(String::from).unwrap_or_default()
    }

    /// Close it.
    pub fn close(&self) {
        self.popover.popdown();
    }

    /// Whether it is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.opener.is_active()
    }

    /// Let it be as high as there is room below the symbol on a screen so high.
    pub fn limit(&self, room: i32) {
        let height = room_below(&self.opener, room);
        self.lines.set_max_content_height(height);
    }
}
