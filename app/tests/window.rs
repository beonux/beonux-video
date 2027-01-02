// SPDX-License-Identifier: GPL-3.0-or-later
//! The window with real films, on a screen that nobody sees.
//!
//! With `SHOTS=FOLDER` some steps also save what the window looks like, and `FILM=FILE` plays
//! another film.

#![deny(unsafe_code)]
#![warn(missing_docs)]

#[path = "support/buffer.rs"]
mod buffer;
#[path = "support/comes.rs"]
mod comes;
#[path = "support/desk.rs"]
mod desk;
#[path = "support/looks.rs"]
mod looks;
#[path = "support/menu.rs"]
mod menu;
#[path = "support/odd.rs"]
mod odd;
#[path = "support/places.rs"]
mod places;
#[path = "support/plays.rs"]
mod plays;
#[path = "support/pretend.rs"]
mod pretend;
#[path = "support/program.rs"]
mod program;
#[path = "support/refuses.rs"]
mod refuses;
#[path = "support/small.rs"]
mod small;
#[path = "support/stage.rs"]
mod stage;
#[path = "support/start.rs"]
mod start;
#[path = "support/words.rs"]
mod words;

/// What is tried, and how.
use gtk::glib;

const TRIES: [(&str, fn()); 80] = [
    ("an empty window asks for a film", looks::empty),
    (
        "every control has room for a finger",
        looks::room_for_a_finger,
    ),
    ("play stays round on the Beonux desktop", looks::round_play),
    ("a narrow window has room for every control", looks::narrow),
    ("the largest letters have room too", looks::large),
    ("the windows wear another set of colours", looks::dressed),
    ("a person opens a film from the menu", menu::film),
    ("the menu tells about the app", menu::tells),
    ("the guide opens once, and Quit ends all", menu::guides),
    ("the menu has the sounds and subtitles too", menu::tracks),
    ("a person chooses the colours in the menu", menu::colours),
    ("the next start has the same colours", menu::remembered),
    ("the colours of a cover follow the desktop", menu::covered),
    ("one press makes the player small", small::shrinks),
    (
        "a small player learns the shape of its film",
        small::learns_its_shape,
    ),
    ("the small player stays dark over a film", small::stays_dark),
    ("the small player has names for a song", small::names),
    ("every way out of the small player", small::leaves),
    ("a line of the menu can stay open", menu::lines),
    ("a film goes on where a person stopped", places::goes_on),
    ("the first page goes on with a film", start::continues),
    ("the places are forgotten", start::forgets),
    ("a file that is no film says so", start::unreadable),
    ("a film without a length has a picture", start::endless),
    ("a film that was too slow is looked at again", start::late),
    ("the first page asks for a film", start::without_films),
    ("a slow disk leaves no window empty", start::slow),
    ("the place of a film on a key is forgotten", start::away),
    ("one picture comes out of a film", start::peeks),
    (
        "a film that is closed at once keeps its place",
        places::too_early,
    ),
    ("a film that is over begins again", places::over),
    ("half of a list is thrown away", places::half_written),
    ("only a whole film has a mark", places::unmarked),
    (
        "a place that cannot be written stops nothing",
        places::unwritten,
    ),
    (
        "a list that cannot be read is not written over",
        places::unread,
    ),
    ("a French person reads French", looks::french),
    ("the controls go away and come back", looks::calm),
    ("a finger shows the controls and hides them", looks::finger),
    (
        "a film plays to its end and begins again",
        plays::to_the_end,
    ),
    (
        "a pause holds the film and a jump shows its place",
        plays::held,
    ),
    ("the keys do what the controls do", plays::keys),
    ("the window takes the shape of its film", plays::fits),
    (
        "the window has the shape of its film from the beginning",
        plays::fits_early,
    ),
    ("the computer stays awake while a film plays", plays::awake),
    ("the knobs move the film and the sound", plays::knobs),
    ("every kind of film is shown", plays::kinds),
    ("another film takes the place of the first", plays::another),
    ("the film fills the screen when asked", plays::full),
    (
        "a file that is no film is refused in words",
        refuses::no_film,
    ),
    (
        "a file that is not there is refused in words",
        refuses::not_there,
    ),
    (
        "a decoder that ends by itself is a damaged film",
        refuses::ended,
    ),
    (
        "a jump after the decoder has ended says so at once",
        refuses::ended_before_a_jump,
    ),
    ("a closed window ends its decoder", refuses::closed),
    ("a person chooses a film in the dialog", program::choose),
    ("the desktop reaches the film through GTK", program::events),
    ("the program plays the films that it is given", program::run),
    ("the controls stay while they are used", looks::used),
    (
        "a window comes with the shape of its film",
        comes::with_its_film,
    ),
    (
        "a window takes the room of its own screen",
        comes::with_its_room,
    ),
    (
        "a film keeps its shape on another screen",
        comes::from_screen_to_screen,
    ),
    (
        "a window comes without a film that is late",
        comes::after_all,
    ),
    ("the subtitles of a film stand under it", words::inside),
    ("a person chooses between two sounds", words::list),
    ("a list on a small screen can be scrolled", comes::scrolls),
    (
        "the subtitles of a file stand above the bar",
        words::from_a_file,
    ),
    ("the media keys reach the film", desk::keys),
    ("the keys reach the window that was used last", desk::turns),
    ("the keys reach one of two films", desk::windows),
    ("the desktop hears only what is new", desk::news),
    ("forms and notes that are odd do no harm", odd::strange),
    (
        "a film goes on behind its damaged part",
        odd::damaged_in_part,
    ),
    ("GTK knows the colours of every film", odd::colours),
    (
        "a card that cannot share its pictures sends copies",
        odd::copies,
    ),
    ("a film whose sound is late begins without it", odd::late),
    (
        "a film whose pictures are late gets its shape",
        odd::late_pictures,
    ),
    ("a film without its loudspeaker plays on", odd::deaf),
    (
        "a sound that stands still does not hold the film",
        odd::still,
    ),
    (
        "a decoder that never stops talking does not fill the memory",
        odd::flooded,
    ),
    (
        "a film that is told again and again is met once",
        odd::told_again,
    ),
    (
        "without a decoder or a sound part no film is opened",
        odd::parts,
    ),
];

fn main() {
    if pretend::is_wanted() {
        return pretend::read();
    }
    // The dialog of GTK itself, as that of a desktop belongs to another program.
    std::env::set_var("GDK_DEBUG", "no-portals");
    // What GTK calls a wrong order of the program ends the tests. A program calls functions that
    // begin with gtk_. GTK's own dialog speaks of another one, when it is closed while it reads.
    let level = glib::LogLevels::LEVEL_CRITICAL;
    glib::log_set_handler(Some("Gtk"), level, false, false, |_, _, said| {
        assert!(
            !(said.starts_with("gtk_") && said.contains("assertion")),
            "{said}"
        );
        eprintln!("{said}");
    });
    stage::forget_recent_files();
    gtk::init().expect("a screen, such as that of xvfb-run");
    beonux_look::style::install(beonux_video_app::window::STYLE);
    let wanted = std::env::args().nth(1).unwrap_or_default();
    for (name, attempt) in TRIES.into_iter().filter(|(name, _)| name.contains(&wanted)) {
        attempt();
        println!("ok    {name}");
    }
    if wanted.is_empty() {
        stage::reach::assert_that_so_many_were_tried(100);
    }
    // Some films were closed before anything was written down.
    let memory = stage::memory();
    if memory.exists() {
        std::fs::remove_dir_all(memory).expect("nothing is left behind");
    }
}
