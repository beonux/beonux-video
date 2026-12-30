// SPDX-License-Identifier: MIT OR Apache-2.0
//! Video Player. See the library.

use std::path::PathBuf;

use beonux_video_app::program::run;
use beonux_video_app::window::{Setup, CALM};

/// Where a distribution puts the program that reads films.
const INSTALLED: &str = "/usr/lib/beonux-video/beonux-video-decoder";

/// The decoder lies beside this program after a build, and in a folder of its own on a
/// computer where it is installed.
fn decoder() -> PathBuf {
    let here = std::env::current_exe().unwrap_or_default();
    let beside = here.with_file_name("beonux-video-decoder");
    if beside.is_file() {
        beside
    } else {
        INSTALLED.into()
    }
}

/// What a person chose in the settings is in the first of these that is set.
fn locale() -> String {
    let names = ["LC_ALL", "LC_MESSAGES", "LANG"];
    let set = names
        .into_iter()
        .filter_map(|name| std::env::var(name).ok());
    set.into_iter()
        .find(|value| !value.is_empty())
        .unwrap_or_default()
}

/// The folder for films, which has another name in each language. When it was deleted, the
/// desktop names the home folder, whose films are nobody's business.
fn films() -> PathBuf {
    let home = gtk::glib::home_dir();
    let folder = gtk::glib::user_special_dir(gtk::glib::UserDirectory::Videos);
    let folder = folder.filter(|folder| *folder != home);
    folder.unwrap_or_else(|| home.join("Videos"))
}

fn main() -> gtk::glib::ExitCode {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    run(Setup {
        decoder: decoder(),
        sink: "pulsesink".to_owned(),
        locale: locale(),
        calm: CALM,
        memory: gtk::glib::user_data_dir().join("beonux-video"),
        films: films(),
        // Beonux draws the frame of each window, and closes it.
        has_buttons: !desktop.to_lowercase().contains("beonux"),
    })
}
