// SPDX-License-Identifier: MIT OR Apache-2.0
//! The conversation with the window.

use std::io::{Error, Result};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

use beonux_common::handover::words::Order;
use beonux_common::handover::{received, Orders, Reader};
use beonux_common::lock::{lock, Rules};
use beonux_video::ask::{Trouble, Wish, TROUBLE};

use crate::decoder::{Call, Decoder};
use crate::pipeline::Out;

/// The window has at most so many pictures of the graphics card. The decoder needs the others.
const PICTURES: u8 = 5;

/// What GStreamer and the drivers of the graphics chips read. No file of a person is there.
const SYSTEM: &[&str] = &[
    "/usr/lib",
    "/usr/share/libdrm",
    "/usr/share/drirc.d",
    "/sys/class",
    "/sys/dev/char",
];

/// Lock this process in, open the film and read it until the window is gone.
///
/// # Errors
///
/// When the window did not start this process, or when Linux cannot lock it in.
pub fn run() -> Result<()> {
    let [count, size] = numbers()?;
    let files = received()?;
    let Ok([film, memory, pieces, orders, cards]) = <[OwnedFd; 5]>::try_from(files) else {
        return Err(Error::other("five open files are needed"));
    };
    // GStreamer looks for its parts now, as it may start a program for that. Nothing of the
    // film was read until the lock is closed.
    gst::init().map_err(Error::other)?;
    let locked = close(&[&film, &memory, &pieces, &orders, &cards]);
    let count = u8::try_from(count).map_err(Error::other)?;
    let (reader, orders) = Reader::new([memory, pieces, orders], count, size)?;
    let reader = locked_in(reader, locked)?;
    let cards = Arc::new(Mutex::new(reader.cards(cards, PICTURES)?));
    let (tell, calls) = channel();
    let heard = tell.clone();
    thread::spawn(move || listen(orders, &heard));
    let mut decoder = Decoder::new(
        film.into(),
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

/// Close everything but these files, the parts of GStreamer and the graphics chips.
///
/// # Errors
///
/// When Linux cannot do it. The process must then read nothing.
pub fn close(files: &[&OwnedFd]) -> Result<()> {
    let keep: Vec<RawFd> = files.iter().map(|file| file.as_raw_fd()).collect();
    let mut read: Vec<PathBuf> = SYSTEM.iter().map(PathBuf::from).collect();
    let mut devices = Vec::new();
    for chip in std::fs::read_dir("/dev/dri")
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = chip.file_name();
        if name.to_string_lossy().starts_with("renderD") {
            devices.push(chip.path());
            // The driver asks Linux which chip it is.
            let about = Path::new("/sys/class/drm").join(name).join("device");
            read.extend(std::fs::canonicalize(about));
        }
    }
    let read: Vec<&Path> = read.iter().map(PathBuf::as_path).collect();
    let devices: Vec<&Path> = devices.iter().map(PathBuf::as_path).collect();
    lock(&Rules {
        keep: &keep,
        read: &read,
        devices: &devices,
    })
}

/// The way to the window, for a process that is locked in. When it is not, the window hears so,
/// and without the way no film is opened.
fn locked_in(reader: Reader, locked: Result<()>) -> Result<Reader> {
    if locked.is_err() {
        reader.note(0, TROUBLE, Trouble::Unlocked.number())?;
    }
    locked.map(|()| reader)
}

/// Hear the window until it is gone.
fn listen(mut orders: Orders, tell: &Sender<Call>) {
    let mut turn = 0;
    while let Ok(order) = orders.hear() {
        match order {
            Order::Turn(new) => turn = new,
            Order::Note { about, value } => {
                let wish = Wish::from_note(about, value);
                let _ = wish.map(|wish| tell.send(Call::Wish(turn, wish)));
            }
            // The reader sees to the places itself.
            Order::Free(_) | Order::FreeCard(_) => {}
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
    fn a_process_with_two_threads_is_not_locked() {
        assert!(
            close(&[]).is_err(),
            "a test runs beside the thread that started it"
        );
    }
}
