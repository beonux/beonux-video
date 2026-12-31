// SPDX-License-Identifier: MIT OR Apache-2.0
//! The way of a film through GStreamer: out of its file, decoded, and into the hand-over.

use std::fs::File;
use std::sync::{Arc, Mutex};

use beonux_common::handover::{Cards, Reader};
use beonux_video::ask::Trouble;
use gst::glib;
use gst::prelude::*;
use gst::{Pipeline, StreamCollection, StreamType};

use crate::parts::{self, is_unreadable, is_wanted};
use crate::sink::Turns;

/// Where everything goes that comes out of a film.
#[derive(Clone)]
pub struct Out {
    pub reader: Reader,
    pub cards: Arc<Mutex<Cards>>,
    /// The bytes of a place in the hand-over.
    pub size: usize,
}

/// What a person has chosen that needs another way through GStreamer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    /// The number of the sound.
    pub sound: u32,
    /// The number of the subtitles, when some are wanted.
    pub subtitles: Option<u32>,
    /// Every picture is copied.
    pub copies: bool,
    /// Only the sound is wanted, as for a song.
    pub is_song: bool,
}

/// What GStreamer tells about the way.
#[derive(Debug)]
pub enum News {
    /// The streams of the film are known.
    Streams(StreamCollection),
    /// The first picture or the first sound is there.
    Begun,
    /// Both are there.
    Ready,
    /// The film does not go on.
    Failed(Trouble),
}

/// What a sink says to the pipeline when it has its first piece.
pub const BEGUN: &str = "begun";

/// A film on its way.
pub struct Way {
    pipeline: Pipeline,
    turns: Arc<Turns>,
    /// What it was made for.
    pub choice: Choice,
}

impl Way {
    /// Open the film and read up to its first picture and its first sound. `tell` hears when
    /// they are there. `start` is the time at which the film begins, when it is known already.
    pub fn new(
        film: &File,
        choice: Choice,
        turn: u32,
        start: Option<u64>,
        out: &Out,
        tell: impl Fn(News) + Send + Sync + 'static,
    ) -> Result<Self, glib::Error> {
        let turns = Turns::new(turn, start);
        let pipeline = parts::connected(film, choice, out, &turns).map_err(failed)?;
        let known = Arc::clone(&turns);
        let hears = move |_: &gst::Bus, message: &gst::Message| {
            let news = news(message);
            if let Some(News::Failed(_)) = news {
                // Here, before the part that failed lets its sink come to the end.
                known.fail();
            }
            news.into_iter().for_each(&tell);
            gst::BusSyncReply::Drop
        };
        let bus = pipeline.bus().ok_or(glib::bool_error!("no bus"));
        let begun = bus.map_err(failed).and_then(|bus| {
            bus.set_sync_handler(hears);
            pipeline.set_state(gst::State::Paused).map_err(failed)
        });
        begun.map(|_| Self {
            pipeline,
            turns,
            choice,
        })
    }

    /// Let the pictures and the sound out.
    pub fn play(&self) {
        // A failure comes as news.
        let _ = self.pipeline.set_state(gst::State::Playing);
        // GStreamer lets nothing out until each sink has its first piece. In a damaged film the
        // first picture may lie behind more sound than there is room for, so nothing would
        // ever move. A sink that is ready therefore begins without the others.
        for sink in self.pipeline.iterate_sinks().into_iter().flatten() {
            let _ = sink.set_state(gst::State::Playing);
        }
    }

    /// Let nothing out any more.
    #[cfg(test)]
    pub fn halt(&self) {
        let _ = self.pipeline.set_state(gst::State::Ready);
    }

    /// Go on from `place` in a new turn, at this speed.
    pub fn jump(&self, turn: u32, place: u64, speed: f64) -> bool {
        self.turns.begin(turn);
        let flags = gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE;
        let (from, none) = (gst::SeekType::Set, gst::SeekType::None);
        let place = place
            .saturating_add(self.turns.start())
            .min(i64::MAX as u64);
        let place = gst::ClockTime::from_nseconds(place);
        let done = self
            .pipeline
            .seek(speed, flags, from, place, none, gst::ClockTime::NONE);
        done.is_ok()
    }

    /// The turn to which belongs what comes out next.
    pub fn turn(&self) -> u32 {
        self.turns.wanted()
    }

    /// What the sinks share.
    pub fn turns(&self) -> &Turns {
        &self.turns
    }

    /// The time at which the film begins.
    pub fn start(&self) -> u64 {
        self.turns.start()
    }

    /// How long the film is, when it says so.
    pub fn length(&self) -> Option<gst::ClockTime> {
        self.pipeline.query_duration()
    }

    /// The form of the pictures, when there are some.
    pub fn pictures(&self) -> Option<gst::Caps> {
        let pad = self.pipeline.by_name("pictures")?.static_pad("sink");
        pad.and_then(|pad| pad.current_caps())
    }

    /// The film has these streams, so it is known how many sinks it will have. False when it
    /// has pictures that nothing here can read. A sound like that is only left out.
    pub fn expect(&self, streams: &StreamCollection) -> bool {
        let wanted = streams
            .iter()
            .filter(|stream| !stream.stream_type().contains(StreamType::TEXT))
            .filter(|stream| is_wanted(streams, stream, self.choice));
        let (unreadable, readable): (Vec<_>, Vec<_>) =
            wanted.partition(|stream| stream.caps().is_some_and(|caps| is_unreadable(&caps)));
        self.turns.expect(readable.len());
        let is_picture = |stream: &gst::Stream| stream.stream_type().contains(StreamType::VIDEO);
        !unreadable.iter().any(is_picture)
    }

    /// Whether nothing moves any more, although `turn` is not over. `last` belongs to whoever
    /// asks, see [`crate::life::Life::is_still`].
    pub fn is_stuck(&self, turn: u32, last: &mut u64) -> bool {
        self.turns.life.is_still(last) && !self.is_over(turn)
    }

    /// Whether everything of this turn came out.
    pub fn is_over(&self, turn: u32) -> bool {
        self.turns.is_over(turn)
    }

    /// The film does not go on. False when the window knows already that the turn is over.
    pub fn fail(&self) -> bool {
        self.turns.fail()
    }

    /// How many sinks are there, and how many are missing.
    pub fn sinks(&self) -> (usize, usize) {
        self.turns.count()
    }

    /// Go on with the sinks that are there.
    pub fn settle(&self) {
        self.turns.expect(self.turns.count().0);
    }
}

impl Drop for Way {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}

/// GStreamer could not even begin.
fn failed(error: impl ToString) -> glib::Error {
    glib::Error::new(gst::CoreError::Failed, &error.to_string())
}

fn news(message: &gst::Message) -> Option<News> {
    match message.view() {
        gst::MessageView::StreamCollection(streams) => {
            Some(News::Streams(streams.stream_collection()))
        }
        gst::MessageView::AsyncDone(_) => Some(News::Ready),
        gst::MessageView::Application(_) => Some(News::Begun),
        gst::MessageView::Error(error) => {
            eprintln!("{}: {}", error.error(), error.debug().unwrap_or_default());
            Some(News::Failed(trouble(&error.error())))
        }
        _ => None,
    }
}

/// Why GStreamer stopped, in the words of the window.
pub fn trouble(error: &glib::Error) -> Trouble {
    if let Some(gst::CoreError::MissingPlugin) = error.kind() {
        return Trouble::Unknown;
    }
    match error.kind() {
        Some(gst::StreamError::CodecNotFound | gst::StreamError::TypeNotFound) => Trouble::Unknown,
        Some(gst::StreamError::Decrypt | gst::StreamError::DecryptNokey) => Trouble::Protected,
        _ => Trouble::Broken,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_error_has_a_word_for_the_window() {
        gst::init().unwrap();
        let word = |error: glib::Error| trouble(&error);
        let missing = glib::Error::new(gst::CoreError::MissingPlugin, "");
        assert_eq!(word(missing), Trouble::Unknown);
        for (error, wanted) in [
            (gst::StreamError::CodecNotFound, Trouble::Unknown),
            (gst::StreamError::TypeNotFound, Trouble::Unknown),
            (gst::StreamError::Decrypt, Trouble::Protected),
            (gst::StreamError::DecryptNokey, Trouble::Protected),
            (gst::StreamError::Decode, Trouble::Broken),
        ] {
            assert_eq!(word(glib::Error::new(error, "")), wanted);
        }
        assert_eq!(word(failed("no bus")), Trouble::Broken);
    }
}
