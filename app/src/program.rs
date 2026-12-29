// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program: one window for each film.

use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gio, glib};

use crate::window::{Setup, Window, STYLE};

/// Start the program. The words of the command line are films.
pub fn run(setup: Setup) -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("org.beonux.Video")
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    let setup = Rc::new(setup);
    app.connect_startup(|_| beonux_look::style::install(STYLE));
    let own = Rc::clone(&setup);
    app.connect_activate(move |app| Window::new(app, own.as_ref().clone()).present());
    app.connect_open(move |app, files, _| {
        for file in files {
            let window = Window::new(app, setup.as_ref().clone());
            window.open(&file.path().unwrap_or_default());
            window.present();
        }
    });
    app.run()
}
