// SPDX-License-Identifier: MIT OR Apache-2.0
//! The open film as a source of GStreamer.
//!
//! GStreamer's own source for files opens them by their name, which a locked process cannot
//! do. The one for open files, `fdsrc`, reads from the start to the end only, so films whose
//! table of contents is at their end would start slowly.

use std::fs::File;
use std::io::ErrorKind;
use std::os::unix::fs::FileExt;
use std::sync::OnceLock;

use gst::glib;
use gst::subclass::prelude::*;
use gst_app::gst_base;
use gst_base::prelude::*;
use gst_base::subclass::prelude::*;

use crate::life::Life;
use crate::marks;

/// The film, and what is known of it.
struct Open {
    film: File,
    size: u64,
    /// See [`marks`].
    name: Option<u64>,
    life: Life,
}

#[derive(Default)]
pub struct Inner {
    film: OnceLock<Open>,
}

#[glib::object_subclass]
impl ObjectSubclass for Inner {
    const NAME: &'static str = "BeonuxFilm";
    type Type = Source;
    type ParentType = gst_base::BaseSrc;
}

impl ObjectImpl for Inner {
    fn constructed(&self) {
        self.parent_constructed();
        self.obj().set_format(gst::Format::Bytes);
    }
}

impl GstObjectImpl for Inner {}

impl ElementImpl for Inner {
    fn metadata() -> Option<&'static gst::subclass::ElementMetadata> {
        static ABOUT: OnceLock<gst::subclass::ElementMetadata> = OnceLock::new();
        Some(ABOUT.get_or_init(|| {
            gst::subclass::ElementMetadata::new(
                "Film",
                "Source/File",
                "Reads an open film",
                "Beonux",
            )
        }))
    }

    fn pad_templates() -> &'static [gst::PadTemplate] {
        static PADS: OnceLock<Vec<gst::PadTemplate>> = OnceLock::new();
        PADS.get_or_init(|| {
            let (out, always) = (gst::PadDirection::Src, gst::PadPresence::Always);
            let pad = gst::PadTemplate::new("src", out, always, &gst::Caps::new_any());
            pad.into_iter().collect()
        })
    }
}

impl BaseSrcImpl for Inner {
    fn start(&self) -> Result<(), gst::ErrorMessage> {
        Ok(())
    }

    fn is_seekable(&self) -> bool {
        true
    }

    fn size(&self) -> Option<u64> {
        self.film.get().map(|open| open.size)
    }

    fn fill(
        &self,
        offset: u64,
        _length: u32,
        buffer: &mut gst::BufferRef,
    ) -> Result<gst::FlowSuccess, gst::FlowError> {
        let open = self.film.get().ok_or(gst::FlowError::Error)?;
        let read = buffer.map_writable().ok().and_then(|mut into| {
            let read = open.life.wait_for(|| open.film.read_at(&mut into, offset));
            marks::rename(open.name, offset, &mut into);
            read.ok()
        });
        let read = read.ok_or(gst::FlowError::Error)?;
        if read == 0 {
            return Err(gst::FlowError::Eos);
        }
        buffer.set_size(read);
        // Those who read MPEG files find their way by these.
        buffer.set_offset(offset);
        buffer.set_offset_end(offset + read as u64);
        Ok(gst::FlowSuccess::Ok)
    }
}

glib::wrapper! {
    /// See [`self`].
    pub struct Source(ObjectSubclass<Inner>)
        @extends gst_base::BaseSrc, gst::Element, gst::Object;
}

impl Source {
    /// A source that reads this film.
    ///
    /// # Errors
    ///
    /// When it is a folder, or when Linux tells nothing about the open file.
    pub fn new(film: &File, life: &Life) -> std::io::Result<Self> {
        let open = film.metadata().and_then(|about| {
            if about.is_dir() {
                return Err(ErrorKind::IsADirectory.into());
            }
            film.try_clone().map(|copy| Open {
                film: copy,
                size: about.len(),
                name: marks::other_name(film),
                life: life.clone(),
            })
        });
        open.map(|open| {
            let source: Self = glib::Object::new();
            let _ = source.imp().film.set(open);
            source
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::film;

    #[test]
    fn it_reads_from_anywhere_and_knows_its_end() {
        gst::init().unwrap();
        let life = Life::default();
        let source = Source::new(&film("words.srt"), &life).unwrap();
        let mut last = 0;
        let read = |place| {
            let mut buffer = gst::Buffer::with_size(4).unwrap();
            let done = source.imp().fill(place, 4, buffer.get_mut().unwrap());
            done.map(|_| buffer)
        };
        assert_eq!(read(2).unwrap().map_readable().unwrap().as_slice(), b"00:0");
        let last_one = read(37).unwrap();
        assert_eq!((last_one.size(), last_one.offset_end()), (1, 38));
        assert_eq!(read(38).unwrap_err(), gst::FlowError::Eos);
        assert_eq!(source.imp().size(), Some(38));
        assert!(!life.is_still(&mut last), "each read is a step");
    }

    #[test]
    fn what_cannot_be_read_is_an_error() {
        gst::init().unwrap();
        let life = Life::default();
        let folder = File::open("/").unwrap();
        assert!(Source::new(&folder, &life).is_err(), "a folder is no film");
        let closed = File::options().write(true).open("/dev/null").unwrap();
        for source in [
            Source::new(&closed, &life).unwrap(),
            // GStreamer can make one by its name, and that has no film.
            glib::Object::new(),
        ] {
            let mut buffer = gst::Buffer::with_size(4).unwrap();
            let done = source.imp().fill(0, 4, buffer.get_mut().unwrap());
            assert_eq!(done.unwrap_err(), gst::FlowError::Error);
        }
    }
}
