// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program: one window for each film.

use std::cell::OnceCell;
use std::rc::Rc;

use beonux_texts::Language;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::dress::{self, Offer};
use crate::remote::{kinds, About, Remote};
use crate::texts;
use crate::window::{Setup, Window, STYLE};

/// What all windows share.
struct Program {
    setup: Setup,
    remote: OnceCell<Rc<Remote>>,
    colours: OnceCell<Rc<Offer>>,
}

impl Program {
    /// Offer the player to the media keys and the lock screen, where there is a desktop.
    fn begin(&self, app: &gtk::Application) {
        beonux_look::style::install(STYLE);
        let display = gtk::gdk::Display::default();
        let file = self.setup.memory.join("colours");
        let offer = display.map(|display| dress::offer(app, &display, file));
        offer
            .into_iter()
            .for_each(|offer| self.colours.set(offer).unwrap_or_default());
        let remote = Remote::find(app, about(&self.setup.locale));
        remote
            .into_iter()
            .for_each(|remote| self.remote.set(remote).unwrap_or_default());
    }

    fn window(&self, app: &gtk::Application) -> Window {
        let window = Window::new(app, self.setup.clone());
        self.remote.get().inspect(|remote| window.hold(remote));
        window
    }
}

/// What the desktop reads about Video Player.
pub fn about(locale: &str) -> About {
    About {
        name: Language::new(locale, texts::FRENCH).say("Video Player"),
        entry: "org.beonux.Video",
        kinds: kinds(include_str!("../data/org.beonux.Video.desktop")),
        speeds: (0.5, 2.0),
        has_lists: false,
    }
}

/// Start the program. The words of the command line are films.
pub fn run(setup: Setup) -> glib::ExitCode {
    beonux_look::portal::run(|| app(setup.clone()))
}

fn app(setup: Setup) -> gtk::Application {
    let app = gtk::Application::builder()
        .application_id("org.beonux.Video")
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    let program = Rc::new(Program {
        setup,
        remote: OnceCell::new(),
        colours: OnceCell::new(),
    });
    let own = Rc::clone(&program);
    app.connect_startup(move |app| own.begin(app));
    let own = Rc::clone(&program);
    app.connect_activate(move |app| own.window(app).present());
    app.connect_open(move |app, files, _| {
        for file in files {
            let window = program.window(app);
            window.open(&file.path().unwrap_or_default());
            window.appear();
        }
    });
    app
}
