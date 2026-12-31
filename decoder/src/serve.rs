// SPDX-License-Identifier: MIT OR Apache-2.0
//! The conversation with the window.

use std::io::{Error, Result};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

use beonux_common::handover::words::Order;
use beonux_common::handover::{received, Cards, Orders, Reader};
use beonux_common::lock::{lock, Rules};
use beonux_video::ask::{Trouble, Wish, TROUBLE};

use crate::decoder::{Call, Decoder};
use crate::pipeline::{Choice, Out};

/// The window has at most so many pictures of the graphics card. The decoder needs the others.
const PICTURES: u8 = 5;

/// What GStreamer reads. No file of a person is there. Fedora keeps its libraries in `lib64`.
const SYSTEM: [&str; 2] = ["/usr/lib", "/usr/lib64"];
/// What the drivers of the graphics chips read beside it.
const GRAPHICS: &[&str] = &[
    "/usr/share/libdrm",
    "/usr/share/drirc.d",
    "/sys/class",
    "/sys/dev/char",
];

/// What the window plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Pictures and sound. The graphics chip may help.
    Film,
    /// Sound alone. The process reaches no device at all.
    Song,
}

/// Lock this process in, open the film and read it until the window is gone.
///
/// # Errors
///
/// When the window did not start this process, or when Linux cannot lock it in.
pub fn run(kind: Kind) -> Result<()> {
    let [count, size] = numbers()?;
    let files = received()?;
    let Ok([film, memory, pieces, orders, cards]) = <[OwnedFd; 5]>::try_from(files) else {
        return Err(Error::other("five open files are needed"));
    };
    // GStreamer looks for its parts now, as it may start a program for that. Nothing of the
    // film was read until the lock is closed.
    let begun = gst::init().map_err(Error::other);
    let count = begun.and_then(|()| u8::try_from(count).map_err(Error::other))?;
    let locked = close(kind, &[&film, &memory, &pieces, &orders, &cards]);
    let files = [memory, pieces, orders];
    let (reader, cards, orders) = ways(files, cards, (count, size), locked)?;
    let cards = Arc::new(Mutex::new(cards));
    let (tell, calls) = channel();
    let heard = tell.clone();
    thread::spawn(move || listen(orders, &heard));
    let choice = Choice {
        is_song: kind == Kind::Song,
        ..Choice::default()
    };
    let mut decoder = Decoder::new(
        film.into(),
        choice,
        Out {
            reader,
            cards,
            size,
        },
        tell,
    );
    decoder.serve(&calls);
    Ok(())
}

/// The two numbers after the name of the program.
fn numbers() -> Result<[usize; 2]> {
    let mut words = std::env::args().skip(1);
    let mut next = || {
        let word = words
            .next()
            .ok_or_else(|| Error::other("COUNT and SIZE are needed"))?;
        word.parse().map_err(Error::other)
    };
    Ok([next()?, next()?])
}

/// Close everything but these files, the parts of GStreamer and, for a film, the graphics chips.
///
/// # Errors
///
/// When Linux cannot do it. The process must then read nothing.
pub fn close(kind: Kind, files: &[&OwnedFd]) -> Result<()> {
    let keep: Vec<RawFd> = files.iter().map(|file| file.as_raw_fd()).collect();
    let (devices, mut read) = match kind {
        Kind::Film => chips(Path::new("/dev/dri"), Path::new("/sys/class/drm")),
        Kind::Song => (Vec::new(), Vec::new()),
    };
    if kind == Kind::Film {
        read.extend(GRAPHICS.iter().map(PathBuf::from));
    }
    read.extend(SYSTEM.map(PathBuf::from));
    let read: Vec<&Path> = read.iter().map(PathBuf::as_path).collect();
    let devices: Vec<&Path> = devices.iter().map(PathBuf::as_path).collect();
    lock(&Rules {
        keep: &keep,
        read: &read,
        devices: &devices,
    })
}

/// The devices of the graphics chips, and what Linux says about each: the driver asks which
/// chip it is. The other devices in that folder can change what is on the screen.
fn chips(devices: &Path, about: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let all = std::fs::read_dir(devices).into_iter().flatten().flatten();
    let chips = all.filter(|one| one.file_name().to_string_lossy().starts_with("renderD"));
    let (names, devices): (Vec<_>, Vec<_>) =
        chips.map(|chip| (chip.file_name(), chip.path())).unzip();
    let about = names.iter().map(|name| about.join(name).join("device"));
    (devices, about.flat_map(std::fs::canonicalize).collect())
}

/// The way to the window, the one for pictures on a graphics card, and what the window asks for.
fn ways(
    files: [OwnedFd; 3],
    cards: OwnedFd,
    (count, size): (u8, usize),
    locked: Result<()>,
) -> Result<(Reader, Cards, Orders)> {
    let opened = Reader::new(files, count, size);
    opened.and_then(|(reader, orders)| {
        let reader = locked_in(reader, locked);
        let both = reader.map(|reader| (reader.cards(cards, PICTURES), reader));
        both.and_then(|(cards, reader)| cards.map(|cards| (reader, cards, orders)))
    })
}

/// The way to the window, for a process that is locked in. When it is not, the window hears so,
/// and without the way no film is opened.
fn locked_in(reader: Reader, locked: Result<()>) -> Result<Reader> {
    if locked.is_err() {
        // When the window is gone too, why the lock does not close is still the first trouble.
        let _ = reader.note(0, TROUBLE, Trouble::Unlocked.number());
    }
    locked.map(|()| reader)
}

/// Hear the window until it is gone.
fn listen(mut orders: Orders, tell: &Sender<Call>) {
    let mut turn = 0;
    while let Ok(order) = orders.hear() {
        // The reader sees to the places itself.
        if let Order::Turn(new) = order {
            turn = new;
        }
        if let Order::Note { about, value } = order {
            let wish = Wish::from_note(about, value);
            let _ = wish.map(|wish| tell.send(Call::Wish(turn, wish)));
        }
    }
    let _ = tell.send(Call::Gone);
}

#[cfg(test)]
mod tests {
    use beonux_common::handover::Event;

    use super::*;
    use crate::support::{next_note, pair};

    #[test]
    fn the_window_hears_when_the_lock_does_not_close() {
        let (mut window, out) = pair();
        let locked = Err(Error::other("this Linux is too old"));
        assert!(locked_in(out.reader.clone(), locked).is_err());
        let told_so = (TROUBLE, Trouble::Unlocked.number());
        assert_eq!(next_note(&mut window), told_so);
        locked_in(out.reader, Ok(())).unwrap().end(0).unwrap();
        assert!(matches!(window.hear().unwrap(), Event::End));
    }

    #[test]
    fn only_the_part_of_a_chip_that_draws_is_open() {
        let folder = std::env::temp_dir().join(format!("beonux-chips-{}", std::process::id()));
        let chip = folder.join("renderD128");
        // A folder stands for the device and for what Linux says about it.
        std::fs::create_dir_all(chip.join("device")).unwrap();
        std::fs::create_dir_all(folder.join("card0/device")).unwrap();
        let (devices, about) = chips(&folder, &folder);
        let real = std::fs::canonicalize(&chip).unwrap().join("device");
        assert_eq!((devices, about), (vec![chip], vec![real]));
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(chips(&folder, &folder), (vec![], vec![]));
    }

    #[test]
    fn a_process_with_two_threads_is_not_locked() {
        assert!(
            close(Kind::Film, &[]).is_err(),
            "a test runs beside the thread that started it"
        );
    }
}
