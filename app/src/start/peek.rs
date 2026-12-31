// SPDX-License-Identifier: MIT OR Apache-2.0
//! One picture out of a film. The locked decoder reads it, as when the film plays, and ends at
//! once.

use std::fs::File;
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use beonux_video::film::Time;
use beonux_video::Film;

use crate::line::Picture;
use crate::news::MOST;
use crate::player::Player;
use crate::reader::News;
use crate::window::now;

/// A film that needs longer lets the others go first.
const PATIENCE: Duration = Duration::from_secs(3);
/// The first pictures of a film are often black. This part of it in a thousand is not.
const INSIDE: u64 = 146;

/// What was seen of a film.
#[derive(Debug)]
pub struct Peek {
    /// The picture.
    pub picture: Picture,
    /// What the decoder says about the film.
    pub film: Film,
}

/// Why there is no picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missed {
    /// It took too long. On a computer with much to do the next look may be in time.
    Late,
    /// This file has none, or it cannot be read.
    Unreadable,
}

/// Look into the film where a person stopped, or a little behind its beginning. This waits for
/// the decoder, so call it on a thread of its own. With `has_copies` the picture does not stay
/// on the graphics card.
///
/// # Errors
///
/// Why there is no picture.
pub fn peek(
    path: &Path,
    decoder: &Path,
    stopped: Option<Time>,
    has_copies: bool,
) -> Result<Peek, Missed> {
    let film = opened(path).ok_or(Missed::Unreadable)?;
    let (tell, heard) = mpsc::sync_channel(MOST);
    let tell = move |news| tell.send(news).unwrap_or_default();
    // Nobody hears it.
    let Ok(mut player) = Player::open(film, decoder, "fakesink", tell) else {
        return Err(Missed::Unreadable);
    };
    player.pause(now());
    if has_copies {
        player.hear(News::Copies, now());
    }
    let end = Instant::now() + PATIENCE;
    loop {
        // A decoder that never stops talking does not hold this for longer.
        let left = end.checked_duration_since(Instant::now());
        let news = left.and_then(|left| heard.recv_timeout(left).ok());
        let news = news.ok_or(Missed::Late)?;
        if let Some(picture) = step(&mut player, news, stopped) {
            let film = player.playing().film().clone();
            return Ok(Peek { picture, film });
        }
        if player.trouble().is_some() {
            return Err(Missed::Unreadable);
        }
    }
}

/// The file. Reading a folder has no end, and opening a pipe waits for somebody who writes.
fn opened(path: &Path) -> Option<File> {
    let about = std::fs::metadata(path).ok()?;
    about.is_file().then(|| File::open(path).ok()).flatten()
}

/// Hear this, go to the place as soon as the film is known, and take the picture from there.
fn step(player: &mut Player, news: News, stopped: Option<Time>) -> Option<Picture> {
    let was_known = player.is_known();
    player.hear(news, now());
    if !player.is_known() {
        return None;
    }
    if !was_known {
        let length = player.playing().film().length.unwrap_or(0);
        let inside = length / 1_000 * INSIDE;
        player.jump_to(stopped.unwrap_or(inside), now());
    }
    // A jump waits until the picture before it was taken.
    while player.is_busy() {
        player.tick(now())?;
    }
    player.tick(now())
}
