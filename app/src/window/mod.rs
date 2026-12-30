// SPDX-License-Identifier: MIT OR Apache-2.0
//! The window: the film, the menu and the name above it, and the controls below.

use std::cell::{Cell, OnceCell, RefCell};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use beonux_texts::Language;
use beonux_video::film::Time;
use beonux_video::Mark;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use crate::bar::{self, Bar, State};
use crate::message::Message;
use crate::player::Player;
use crate::reader::News;
use crate::remote::Hold;
use crate::screen::Screen;
use crate::small::Small;
use crate::start::Start;
use crate::subtitles::Beside;
use crate::texts::{self, Said};
use crate::texture::texture;
use crate::top::Top;
use crate::width::Width;

/// Long enough to look for a control and to reach it.
pub const CALM: Duration = Duration::from_secs(3);
/// A window waits so long for the shape of its film, and no longer.
pub const PATIENCE: Duration = Duration::from_secs(2);

/// What the window needs from outside.
#[derive(Clone, Debug)]
pub struct Setup {
    /// The program that reads films.
    pub decoder: PathBuf,
    /// The part of GStreamer that plays the sound.
    pub sink: String,
    /// The locale of the person, such as `fr_FR.UTF-8`.
    pub locale: String,
    /// The folder in which the app remembers what a person chose.
    pub memory: PathBuf,
    /// The folder in which the start page looks for films.
    pub films: PathBuf,
    /// The controls go away when nobody has moved for so long, see [`CALM`].
    pub calm: Duration,
    /// The desktop draws no buttons to close or minimise a window, so the window has its own.
    pub has_buttons: bool,
}

/// The widgets of a window.
#[derive(Debug)]
struct Parts {
    setup: Setup,
    language: Rc<Language>,
    screen: Screen,
    /// Lets the film reach the screen without a copy, where the desktop can do that.
    film: gtk::GraphicsOffload,
    /// The edge above, and what shows and hides it.
    top: Top,
    above: gtk::Revealer,
    lines: Lines,
    bottom: gtk::Revealer,
    bar: Bar,
    /// The controls of the small player, and what shows and hides them.
    foot: gtk::Revealer,
    small: Small,
    message: Message,
    start: Rc<Start>,
    /// The subtitles.
    words: gtk::Label,
}

mod deeds;
mod desktop;
mod listen;
mod menu;
pub mod places;
mod small;
mod start;
mod tracks;

use menu::fill;
pub(crate) use menu::move_into;
pub use menu::{Lines, SETS};

mod imp {
    use super::*;

    /// See [`super::Window`].
    #[derive(Debug, Default)]
    pub struct Window {
        pub(super) parts: OnceCell<Parts>,
        pub(super) player: RefCell<Option<Player>>,
        /// Which film this is. What the decoder of an older one still says is not heard.
        pub(super) film: Cell<u32>,
        /// It asks for pictures once for each picture of the screen.
        pub(super) ticks: RefCell<Option<gtk::TickCallbackId>>,
        /// Counts what a person did, so that only the last wait hides the controls.
        pub(super) moves: Cell<u32>,
        pub(super) pointer: Cell<(f64, f64)>,
        /// It is in the window.
        pub(super) is_inside: Cell<bool>,
        /// The computer stays awake while this is held.
        pub(super) awake: Cell<Option<u32>>,
        /// The end that the media keys and the lock screen reach.
        pub(super) hold: RefCell<Option<Hold>>,
        /// Where the film is on the disk.
        pub(super) path: RefCell<PathBuf>,
        /// What it is known by, as soon as that is known.
        pub(super) mark: Cell<Option<Mark>>,
        /// Where a person stopped in it, until the film goes there.
        pub(super) stopped: Cell<Option<Time>>,
        /// The last place in it that was written down.
        pub(super) noted: Cell<Time>,
        /// The room on the screen where it is.
        pub(super) room: Cell<Option<(i32, i32)>>,
        /// So many pixels of that screen are a point, or 0 as long as nobody has said it.
        pub(super) scale: Cell<f64>,
        /// The last size that it took from a film. A person may have chosen another one since.
        pub(super) taken: Cell<(i32, i32)>,
        /// The size when the desktop spoke last. GTK cuts it to a new room before it asks here.
        pub(super) before: Cell<(i32, i32)>,
        /// When it was carried to another screen.
        pub(super) carried: Cell<Option<Instant>>,
        /// The size before it became small, and the one that it had taken from its film.
        pub(super) kept: Cell<Option<[(i32, i32); 2]>>,
        /// It comes to the screen as soon as it is ready.
        pub(super) is_awaited: Cell<bool>,
        /// The files with subtitles beside it.
        pub(super) files: RefCell<Vec<Beside>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Window {
        const NAME: &'static str = "BeonuxVideoWindow";
        type Type = super::Window;
        type ParentType = gtk::ApplicationWindow;
    }

    impl ObjectImpl for Window {}
    impl WidgetImpl for Window {}
    impl WindowImpl for Window {
        fn close_request(&self) -> glib::Propagation {
            // The decoder ends here. `destroy` comes later, or never when the program ends.
            self.obj().put_away();
            drop(self.hold.take());
            self.parent_close_request()
        }
    }
    impl ApplicationWindowImpl for Window {}
}

glib::wrapper! {
    /// A window with one film.
    pub struct Window(ObjectSubclass<imp::Window>)
        @extends gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
            gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

/// The time by which the pictures of the screen are counted.
pub(crate) fn now() -> Time {
    u64::try_from(glib::monotonic_time()).unwrap_or(0) * 1_000
}

/// Something over the film that comes and goes.
fn revealer(child: &impl IsA<gtk::Widget>, place: gtk::Align) -> gtk::Revealer {
    gtk::Revealer::builder()
        .transition_type(gtk::RevealerTransitionType::Crossfade)
        .child(child)
        .valign(place)
        .reveal_child(true)
        .build()
}

/// The bar over the lower edge of the film, as wide as in the drawing where there is room.
fn below(bar: &Bar) -> gtk::Revealer {
    let below = revealer(&Width::new(&bar.all, 786), gtk::Align::End);
    below.set_halign(gtk::Align::Center);
    below.set_margin_bottom(21);
    below.set_margin_start(13);
    below.set_margin_end(13);
    below
}

/// The subtitles, on a ground of their own. A finger reaches the film through them.
fn words() -> gtk::Label {
    gtk::Label::builder()
        .css_classes(["words"])
        .justify(gtk::Justification::Center)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::End)
        .margin_start(21)
        .margin_end(21)
        .wrap(true)
        .can_target(false)
        .visible(false)
        .build()
}

impl Window {
    /// An empty window.
    pub fn new(app: &gtk::Application, setup: Setup) -> Self {
        let window: Self = glib::Object::builder()
            .property("application", app)
            .property("default-width", 1165)
            .property("default-height", 720)
            .property("decorated", setup.has_buttons)
            .build();
        window.add_css_class("beonux");
        let language = Rc::new(Language::new(&setup.locale, texts::FRENCH));
        window.set_title(Some(&language.say("Video Player")));
        window.fill(setup, language);
        window
    }

    fn fill(&self, setup: Setup, language: Rc<Language>) {
        let bar = Bar::new(Rc::clone(&language));
        let top = Top::new(Rc::clone(&language));
        let small = Small::new(Rc::clone(&language), [bar::BACK, bar::FORWARD]);
        let screen = Screen::default();
        screen.set_focusable(true);
        let parts = Parts {
            film: gtk::GraphicsOffload::new(Some(&screen)),
            screen,
            above: revealer(&top.all, gtk::Align::Start),
            lines: fill(&top, &bar.tracks, &language),
            top,
            bottom: below(&bar),
            foot: revealer(&small.all, gtk::Align::End),
            small,
            message: Message::new(&language),
            start: Rc::new(Start::new(Rc::clone(&language))),
            setup,
            language,
            bar,
            words: words(),
        };
        let handle = gtk::WindowHandle::new();
        handle.set_child(Some(&parts.film));
        let all = gtk::Overlay::new();
        all.set_child(Some(&handle));
        all.add_overlay(&self.ruler());
        all.add_overlay(&parts.words);
        all.add_overlay(&parts.message.all);
        all.add_overlay(&parts.start.all);
        all.add_overlay(&parts.above);
        all.add_overlay(&parts.bottom);
        parts.foot.set_visible(false);
        all.add_overlay(&parts.foot);
        self.set_child(Some(&all));
        self.imp().parts.set(parts).expect("it is filled once");
        self.say(Some(texts::EMPTY));
        self.listen();
        self.connect_map(Self::stay_awake);
        self.connect_map(Self::welcome);
        self.connect_realize(Self::ask_for_room);
        self.reveal(false);
    }

    fn parts(&self) -> &Parts {
        self.imp().parts.get().expect("a window is filled at once")
    }

    /// Say something in the place of the film, or show the film.
    fn say(&self, said: Option<Said>) {
        let parts = self.parts();
        parts.message.say(said, &parts.language);
        parts.start.clear();
        // The film lies on black. Words lie on the colour of the theme, so they can be read.
        let is_film = said.is_none();
        self.set_small(is_film && self.is_small());
        parts.film.set_black_background(is_film);
        parts.film.set_visible(is_film);
        parts.top.lie_over(is_film);
        if is_film {
            self.add_css_class("film");
        } else {
            self.remove_css_class("film");
        }
    }

    /// The controls, for a program that tests them.
    pub fn bar(&self) -> &Bar {
        &self.parts().bar
    }

    /// The menu and the buttons above the film.
    pub fn top(&self) -> &Top {
        &self.parts().top
    }

    /// The controls of the small player.
    pub fn small(&self) -> &Small {
        &self.parts().small
    }

    /// What the menu holds.
    pub fn lines(&self) -> &Lines {
        &self.parts().lines
    }

    /// The film on the screen.
    pub fn screen(&self) -> &Screen {
        &self.parts().screen
    }

    /// What is said in the place of a film.
    pub fn message(&self) -> &Message {
        &self.parts().message
    }

    /// Whether the controls are there.
    pub fn is_revealed(&self) -> bool {
        self.parts().bottom.reveals_child()
    }

    /// Do something with the film, if there is one, and show what came of it.
    fn change(&self, deed: impl FnOnce(&mut Player, Time)) {
        if let Some(player) = self.imp().player.borrow_mut().as_mut() {
            deed(player, now());
        }
        self.show_state();
    }

    /// Something about the film, or nothing without one.
    pub fn ask<T>(&self, question: impl FnOnce(&Player, Time) -> T) -> Option<T> {
        let player = self.imp().player.borrow();
        player.as_ref().map(|player| question(player, now()))
    }

    /// Open a film and play it.
    pub fn open(&self, path: &Path) {
        self.put_away();
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let parts = self.parts();
        parts.top.show_name(&name);
        self.imp().path.replace(path.to_owned());
        self.set_title(Some(&name));
        match self.start(path) {
            Some(player) => {
                self.imp().player.replace(Some(player));
                self.say(None);
                // The space bar is for the film, and not for the button that happens to be first.
                GtkWindowExt::set_focus(self, Some(self.screen()));
                self.recognize(path);
            }
            None => self.say(Some(texts::NOT_OPENED)),
        }
        self.show_state();
        self.wake();
    }

    fn start(&self, path: &Path) -> Option<Player> {
        // Reading a folder has no end, and opening a pipe waits for somebody who writes.
        let is_file = std::fs::metadata(path).is_ok_and(|about| about.is_file());
        let film = is_file.then(|| File::open(path).ok()).flatten()?;
        let number = self.imp().film.get();
        let window = glib::SendWeakRef::from(self.downgrade());
        let tell = move |news| {
            let (window, mut news) = (window.clone(), Some(news));
            // Always through the main loop, so it runs on the thread of the window.
            glib::idle_add_full(glib::Priority::DEFAULT, move || {
                let heard = window.upgrade().zip(news.take());
                let heard = heard.into_iter();
                heard.for_each(|(window, news)| window.hear(number, news));
                glib::ControlFlow::Break
            });
        };
        let setup = &self.parts().setup;
        let player = Player::open(film, &setup.decoder, &setup.sink, tell);
        player
            .inspect_err(|error| eprintln!("beonux-video: {}", error.0))
            .ok()
    }

    /// Stop the film. Its decoder ends.
    fn put_away(&self) {
        let imp = self.imp();
        self.remember(0);
        imp.mark.set(None);
        imp.stopped.set(None);
        imp.noted.set(0);
        imp.film.set(imp.film.get().wrapping_add(1));
        drop(imp.player.take());
        self.parts().screen.show_picture(None);
        self.show_state();
    }

    fn hear(&self, film: u32, news: News) {
        if film != self.imp().film.get() {
            return;
        }
        let about = if let News::Film(film) = &news {
            self.offer(film);
            film.size.map(|size| (size, film.turned))
        } else {
            None
        };
        about.inspect(|&(size, turned)| {
            self.parts().screen.set_shape(size, turned);
            self.fit();
        });
        self.change(|player, now| player.hear(news, now));
        self.go_on();
        self.come_if_ready();
    }

    /// Bring everything in line with the film.
    fn show_state(&self) {
        if let Some(trouble) = self.ask(|player, _| player.trouble()) {
            self.say(trouble.map(texts::trouble));
            if trouble.is_some() {
                self.reveal(true);
            }
        }
        self.show_bar();
        self.run();
        self.show_tracks();
        self.stay_awake();
        self.tell_the_desktop();
    }

    fn show_bar(&self) {
        let state = self.ask(|player, now| {
            let playing = player.playing();
            State {
                is_wanted: player.is_wanted(),
                place: playing.place(now),
                length: playing.film().length,
                volume: playing.volume(),
                speed: playing.speed(),
            }
        });
        state.inspect(|&state| {
            let parts = self.parts();
            parts.bar.show(state);
            parts.small.show(state.is_wanted, state.place, state.length);
        });
    }

    /// Ask for pictures as long as some may be due.
    fn run(&self) {
        let is_busy = self.ask(|player, _| player.is_busy()).unwrap_or(false);
        let mut ticks = self.imp().ticks.borrow_mut();
        if is_busy && ticks.is_none() {
            *ticks = Some(self.add_tick_callback(|window, _| window.tick()));
        } else if !is_busy {
            if let Some(id) = ticks.take() {
                id.remove();
            }
            drop(ticks);
            // The picture after a jump comes although nothing plays.
            self.show_due();
        }
    }

    fn tick(&self) -> glib::ControlFlow {
        self.show_due();
        self.show_words();
        self.remember(places::STEP);
        let is_busy = self.ask(|player, _| player.is_busy()).unwrap_or(false);
        if !is_busy {
            // The film is over. This callback ends by itself.
            self.imp().ticks.take();
            self.show_state();
            self.wake();
            return glib::ControlFlow::Break;
        }
        if self.is_revealed() {
            self.show_bar();
        }
        glib::ControlFlow::Continue
    }

    fn show_due(&self) {
        let mut player = self.imp().player.borrow_mut();
        let due = player.as_mut().and_then(|player| player.tick(now()));
        let Some(picture) = due else { return };
        let texture = texture(picture, &WidgetExt::display(self));
        if texture.is_some() {
            self.parts().screen.show_picture(texture);
        } else {
            player
                .iter_mut()
                .for_each(|player| player.hear(News::Copies, now()));
        }
    }
}

/// The rules of this window, after those that every window shares.
pub const STYLE: &str = concat!(
    include_str!("../controls.css"),
    include_str!("../style.css")
);
