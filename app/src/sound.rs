// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sound of the film, on its way to the sound server.

use std::sync::{Arc, Weak};

use beonux_video::film::Time;
use gst::prelude::*;
use gst_app::{AppSrc, AppSrcCallbacks, AppStreamType};

use crate::line::Line;

/// Plays what the [`Line`] has.
#[derive(Debug)]
pub struct Sound {
    all: gst::Pipeline,
    volume: gst::Element,
    line: Arc<Line>,
    is_open: bool,
}

/// A sound source for a [`Line`], and the parts behind it. `sink` is what plays it, as `gst-launch-1.0`
/// writes it, such as `pulsesink`.
fn parts(sink: &str) -> Result<(gst::Pipeline, AppSrc, gst::Element), gst::glib::Error> {
    let source = AppSrc::builder()
        .format(gst::Format::Time)
        .stream_type(AppStreamType::Seekable)
        .build();
    let make = |name| gst::parse::launch(name);
    let volume = make("volume")?;
    let ways = [
        source.clone().upcast(),
        make("queue max-size-time=100000000")?,
        make("audioconvert")?,
        make("audioresample")?,
        volume.clone(),
        gst::parse::bin_from_description(sink, true)?.upcast(),
    ];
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

impl Sound {
    /// Nothing is heard yet, and the sound server is not asked for anything.
    ///
    /// # Errors
    ///
    /// When a part of GStreamer is not there.
    pub fn new(sink: &str) -> Result<Self, gst::glib::Error> {
        gst::init()?;
        let (all, source, volume) = parts(sink)?;
        let line = Arc::new(Line::new(source.clone()));
        source.set_callbacks(callbacks(&line));
        let deaf = Arc::downgrade(&line);
        let bus = all.bus().expect("a pipeline has a bus");
        bus.set_sync_handler(move |_, message| {
            let is_broken = message.type_() == gst::MessageType::Error;
            deaf.upgrade()
                .filter(|_| is_broken)
                .inspect(|line| line.deafen());
            gst::BusSyncReply::Drop
        });
        Ok(Self {
            all,
            volume,
            line,
            is_open: false,
        })
    }

    /// Where the sound waits, and the pictures with it.
    pub fn line(&self) -> &Arc<Line> {
        &self.line
    }

    /// The film has sound, so ask the sound server for a place.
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

fn callbacks(line: &Arc<Line>) -> AppSrcCallbacks {
    let line: Weak<Line> = Arc::downgrade(line);
    AppSrcCallbacks::builder()
        .need_data(move |_, _| {
            line.upgrade().inspect(|line| line.pump());
        })
        // Every restart begins at 0, where the line begins as well.
        .seek_data(|_, _| true)
        .build()
}

impl Drop for Sound {
    fn drop(&mut self) {
        // It holds the sound server until it is told to stop.
        let _ = self.all.set_state(gst::State::Null);
    }
}
