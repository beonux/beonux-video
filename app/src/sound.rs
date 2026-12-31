// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sound on its way to the sound server. Audio Player uses it too.

use std::sync::{Arc, Weak};

use beonux_video::film::Time;
use gst::prelude::*;
use gst_app::{AppSrc, AppSrcCallbacks, AppStreamType};

/// What has the sound that is played.
pub trait Waits: Send + Sync + 'static {
    /// The sound is ready for what comes, from 0 on.
    fn open(&self);
    /// The sound asks for more.
    fn pump(&self);
    /// Nobody hears the sound, as this computer has no loudspeaker or no sound server.
    fn deafen(&self);
    /// Everything was heard.
    fn finish(&self) {}
}

/// Plays what `W` has.
#[derive(Debug)]
pub struct Sound<W> {
    all: gst::Pipeline,
    volume: gst::Element,
    line: Arc<W>,
    is_open: bool,
}

/// What stands between a source and what plays it. The volume is the last one.
const BEHIND: [&str; 4] = [
    "queue max-size-time=100000000",
    "audioconvert",
    "audioresample",
    "volume",
];

/// One part from its name and its settings, such as `queue max-size-time=100000000`. GStreamer
/// can read that by itself, but not the one that Audio Player brings along on a Mac.
fn made(text: &str) -> Result<gst::Element, gst::glib::Error> {
    let mut words = text.split_whitespace();
    let part = gst::ElementFactory::make(words.next().unwrap_or_default());
    let settings = words.filter_map(|word| word.split_once('='));
    let part = settings.fold(part, |part, (name, value)| {
        part.property_from_str(name, value)
    });
    part.build().map_err(broken)
}

/// A source of sound, and the parts behind it. `sink` is what plays it, as `gst-launch-1.0`
/// writes it, such as `pulsesink`.
fn parts(sink: &str) -> Result<(gst::Pipeline, AppSrc, gst::Element), gst::glib::Error> {
    let source = AppSrc::builder()
        .format(gst::Format::Time)
        .stream_type(AppStreamType::Seekable)
        .build();
    let behind = BEHIND.into_iter().chain(sink.split(" ! ")).map(made);
    let ways = [Ok(source.clone().upcast())].into_iter().chain(behind);
    let ways = ways.collect::<Result<Vec<_>, _>>()?;
    let volume = ways[BEHIND.len()].clone();
    let all = gst::Pipeline::new();
    let whole = all
        .add_many(&ways)
        .and_then(|()| gst::Element::link_many(&ways));
    whole.map_err(broken)?;
    Ok((all, source, volume))
}

fn broken(error: gst::glib::BoolError) -> gst::glib::Error {
    gst::glib::Error::new(gst::CoreError::Failed, &error.to_string())
}

impl<W: Waits> Sound<W> {
    /// Nothing is heard yet, and the sound server is not asked for anything. `line` makes what
    /// gives its sound to the source.
    ///
    /// # Errors
    ///
    /// When a part of GStreamer is not there.
    pub fn new(sink: &str, line: impl FnOnce(AppSrc) -> W) -> Result<Self, gst::glib::Error> {
        let (all, source, volume) = gst::init().and_then(|()| parts(sink))?;
        let line = Arc::new(line(source.clone()));
        source.set_callbacks(callbacks(&line));
        let deaf = Arc::downgrade(&line);
        let bus = all.bus().expect("a pipeline has a bus");
        bus.set_sync_handler(move |_, message| {
            let line = deaf.upgrade();
            match message.type_() {
                gst::MessageType::Error => line.inspect(|line| line.deafen()),
                gst::MessageType::Eos => line.inspect(|line| line.finish()),
                _ => None,
            };
            gst::BusSyncReply::Drop
        });
        Ok(Self {
            all,
            volume,
            line,
            is_open: false,
        })
    }

    /// Where the sound waits.
    pub fn line(&self) -> &Arc<W> {
        &self.line
    }

    /// There is something to hear, so ask the sound server for a place.
    pub fn open(&mut self) {
        self.settle(self.all.set_state(gst::State::Paused).is_ok());
    }

    /// Forget what was not heard yet. The time that was heard begins at 0 again.
    pub fn restart(&mut self) {
        if !self.is_open {
            return;
        }
        let _ = self.all.set_state(gst::State::Paused);
        let done = self
            .all
            .seek_simple(gst::SeekFlags::FLUSH, gst::ClockTime::ZERO);
        self.settle(done.is_ok());
    }

    fn settle(&mut self, is_open: bool) {
        self.is_open = is_open;
        if is_open {
            self.line.open();
        } else {
            self.line.deafen();
        }
    }

    /// Let the sound go on.
    pub fn play(&self) {
        self.go_to(gst::State::Playing);
    }

    /// Hold it.
    pub fn pause(&self) {
        self.go_to(gst::State::Paused);
    }

    fn go_to(&self, state: gst::State) {
        if self.is_open && self.all.set_state(state).is_err() {
            self.line.deafen();
        }
    }

    /// How much was heard since the last restart.
    pub fn heard(&self) -> Time {
        let heard = self.all.query_position::<gst::ClockTime>();
        heard.map_or(0, gst::ClockTime::nseconds)
    }

    /// `volume` from 0 to 100. The middle sounds half as loud, as an ear hears it.
    pub fn set_volume(&self, volume: u8) {
        let part = f64::from(volume) / 100.0;
        self.volume.set_property("volume", part * part * part);
    }
}

fn callbacks<W: Waits>(line: &Arc<W>) -> AppSrcCallbacks {
    let line: Weak<W> = Arc::downgrade(line);
    AppSrcCallbacks::builder()
        .need_data(move |_, _| {
            line.upgrade().inspect(|line| line.pump());
        })
        // Every restart begins at 0, where the line begins as well.
        .seek_data(|_, _| true)
        .build()
}

impl<W> Sound<W> {
    /// Give the place at the sound server back. Nothing is heard until it is open again.
    pub fn close(&mut self) {
        self.is_open = false;
        let _ = self.all.set_state(gst::State::Null);
    }
}

impl<W> Drop for Sound<W> {
    fn drop(&mut self) {
        // It holds the sound server until it is told to stop.
        self.close();
    }
}
