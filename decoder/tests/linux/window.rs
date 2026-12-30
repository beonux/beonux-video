// SPDX-License-Identifier: MIT OR Apache-2.0
//! A window without a screen: it takes what the decoder sends and writes it down.

use std::fs::File;
use std::io::{Seek, Write};
use std::os::fd::OwnedFd;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::Duration;

use beonux_common::handover::words::{Bytes, Picture, Piece, Points, Sound};
use beonux_common::handover::{hand, Event, Handover, Held, Window};
use beonux_video::ask::{read_film, read_line, Trouble, Wish, FILM, LINE, TROUBLE};
use beonux_video::Film;

const PLACES: u8 = 6;
/// Room for a picture of 160 by 90 with 10 bits, and for all that is said of a film.
pub const PLACE: usize = 64 * 1024;
/// No film of these tests takes so long. A decoder that does is ended.
const LONGEST: Duration = Duration::from_secs(20);

/// One picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    /// Its time in milliseconds.
    pub time: u64,
    /// The number that its light tells. Nothing for a picture that stayed on the chip.
    pub number: Option<u64>,
}

/// Everything that came in one turn.
#[derive(Debug, Default)]
pub struct Turn {
    pub film: Option<Film>,
    pub pictures: Vec<Seen>,
    /// The subtitles: from when until when in milliseconds, and their words.
    pub lines: Vec<(u64, u64, String)>,
    /// The time of each piece in milliseconds, and its form.
    pub sounds: Vec<(u64, Sound)>,
    /// How often the first channel went from clearly below 0 to clearly above.
    pub swings: u32,
    /// The first channel was clearly below 0 last.
    is_below: bool,
}

impl Turn {
    /// The swings of the tone in one second of what was heard.
    pub fn tone(&self) -> f64 {
        let seconds: f64 = self
            .sounds
            .iter()
            .map(|(_, sound)| f64::from(sound.frames) / f64::from(sound.rate))
            .sum();
        f64::from(self.swings) / seconds
    }

    fn piece(&mut self, held: &Held, time: u64) {
        match held.piece() {
            Piece::Picture(picture) => self.picture(held, time, picture),
            Piece::Sound(sound) => self.sound(held, time, sound),
            Piece::Bytes(Bytes { about, .. }) => {
                let mut bytes = vec![0; held.bytes()];
                held.copy(&mut bytes);
                self.bytes(about, &bytes, time);
            }
        }
    }

    fn bytes(&mut self, about: u8, bytes: &[u8], time: u64) {
        if about == LINE {
            // A line needs its exact time.
            let line = read_line(bytes, time * 1_000_000).expect("a line that can be");
            let end = line.shown.end / 1_000_000;
            return self.lines.push((time, end, line.text));
        }
        assert_eq!(about, FILM);
        let is_first = self.pictures.is_empty() && self.sounds.is_empty();
        let is_sizeless = self.film.as_ref().is_some_and(|film| film.size.is_none());
        assert!(
            is_first || is_sizeless,
            "told first, again only for its size"
        );
        self.film = Some(read_film(bytes).expect("a film that can be"));
    }

    fn picture(&mut self, held: &Held, time: u64, picture: Picture) {
        let mut bytes = vec![0; held.bytes()];
        held.copy(&mut bytes);
        // A point in the middle: the light of the whole picture is the same.
        let row = picture.row as usize * (picture.height as usize / 2);
        let light = match picture.points {
            Points::P010 => u32::from(u16::from_le_bytes([bytes[row + 80], bytes[row + 81]])) / 256,
            _ => bytes[row + 80].into(),
        };
        let number = Some(u64::from(light.saturating_sub(14) / 4));
        self.pictures.push(Seen { time, number });
    }

    fn sound(&mut self, held: &Held, time: u64, sound: Sound) {
        let mut bytes = vec![0; held.bytes()];
        held.copy(&mut bytes);
        for frame in bytes.chunks_exact(4 * usize::from(sound.channels)) {
            let value = f32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
            // A little noise around 0 is no swing.
            self.swings += u32::from(self.is_below && value > 0.02);
            self.is_below = value < if self.is_below { 0.02 } else { -0.02 };
        }
        self.sounds.push((time, sound));
    }
}

pub struct Opened {
    pub window: Window,
    child: Child,
    /// Ends the watch.
    _watch: Sender<()>,
    /// The watch had to end the decoder.
    late: Arc<AtomicBool>,
}

impl Drop for Opened {
    fn drop(&mut self) {
        // The window ends the process, whatever it is doing.
        let _ = self.child.kill();
        self.child.wait().unwrap();
    }
}

pub fn path(name: &str) -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "tests/films", name]
        .iter()
        .collect()
}

/// Open a film of the tests.
pub fn open(name: &str) -> Opened {
    open_file(File::open(path(name)).unwrap(), PLACE, &[])
}

/// Open these bytes.
pub fn open_bytes(bytes: &[u8]) -> Opened {
    let place = std::env::temp_dir().join(format!("beonux-video-{}", std::process::id()));
    let mut file = File::options()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&place)
        .unwrap();
    // The open file is enough: its name is gone before the decoder starts.
    std::fs::remove_file(&place).unwrap();
    file.write_all(bytes).unwrap();
    file.rewind().unwrap();
    open_file(file, PLACE, &[])
}

/// The program, with these places and open files.
pub fn command(size: usize, files: Vec<OwnedFd>) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_beonux-video-decoder"));
    command.args([PLACES.to_string(), size.to_string()]);
    if std::env::var_os("SHOW").is_none() {
        command.stderr(Stdio::null());
    }
    hand(&mut command, files);
    command
}

/// Open a film with places of `size` bytes and these words in the environment.
pub fn open_file(film: File, size: usize, words: &[(&str, &str)]) -> Opened {
    let Handover { mut window, files } = Handover::new(PLACES, size).unwrap();
    let cards = window.open_cards().unwrap();
    let all = [film.into()].into_iter().chain(files).chain([cards]);
    let mut command = command(size, all.collect());
    let child = command.envs(words.iter().copied()).spawn().unwrap();
    let (watch, ended) = channel();
    let id = child.id().to_string();
    let late = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&late);
    std::thread::spawn(move || {
        if ended.recv_timeout(LONGEST) == Err(RecvTimeoutError::Timeout) {
            seen.store(true, Ordering::SeqCst);
            let _ = Command::new("kill").args(["-9", &id]).status();
        }
    });
    Opened {
        window,
        child,
        _watch: watch,
        late,
    }
}

impl Opened {
    pub fn wish(&self, wish: Wish) {
        let (about, value) = wish.note();
        let remote = self.window.remote();
        match wish {
            Wish::Jump(_) => drop(remote.new_turn(about, value).unwrap()),
            _ => remote.note(about, value).unwrap(),
        }
    }

    /// Jump to this millisecond.
    pub fn jump(&self, time: u64) {
        self.wish(Wish::Jump(time * 1_000_000));
    }

    /// Copy every picture from now on, so that the test can look at them, and begin again.
    pub fn copied(self) -> Self {
        self.wish(Wish::Copies);
        self.jump(0);
        self
    }

    /// Take everything until the turn is over.
    pub fn play(&mut self) -> Result<Turn, Trouble> {
        self.play_with(|| ())
    }

    /// The same, and do `each` for every piece before it goes back.
    pub fn play_with(&mut self, each: impl Fn()) -> Result<Turn, Trouble> {
        let mut turn = Turn::default();
        loop {
            // A decoder that ends by itself has found something broken.
            let event = self.window.hear().map_err(|_| {
                assert!(!self.late.load(Ordering::SeqCst), "the decoder hangs");
                Trouble::Broken
            })?;
            each();
            match event {
                Event::Card(_, time) => turn.pictures.push(Seen {
                    time: time / 1_000_000,
                    number: None,
                }),
                Event::Piece(held, time) => turn.piece(&held, time / 1_000_000),
                Event::Note { about, value } => {
                    assert_eq!(about, TROUBLE);
                    return Err(Trouble::from_number(value));
                }
                Event::End => return Ok(turn),
            }
        }
    }

    /// How the decoder ended by itself.
    pub fn end(&mut self) -> std::process::ExitStatus {
        self.child.wait().unwrap()
    }
}
