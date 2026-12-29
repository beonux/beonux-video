// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the sound of an MP3 file begins and ends.
//!
//! An MP3 file has a little silence at both ends. Its first frame can say how much, so that an
//! album plays without gaps. LAME began that, and GStreamer believes it only under the name of
//! LAME. ffmpeg writes the same under its own name. So its name is changed on the way.

use std::fs::File;
use std::os::unix::fs::FileExt;

const LAME: [u8; 4] = *b"LAME";
/// The names that ffmpeg gives itself.
const OTHERS: [&[u8; 4]; 2] = [b"Lavc", b"Lavf"];
/// Where the mark stands in the first frame: it depends on the kind of the frame.
const PLACES: [usize; 3] = [36, 21, 13];
/// The four numbers of the mark: how many frames, how many bytes, where they are, how good.
const FULL: [u8; 4] = [0, 0, 0, 15];
/// From the mark to the name, when all of them are there.
const NAME: usize = 120;

/// The place of a name that has to be changed.
pub fn other_name(film: &File) -> Option<u64> {
    let start = first_frame(film)?;
    let mut frame = [0; PLACES[0] + NAME + LAME.len()];
    film.read_exact_at(&mut frame, start).ok()?;
    let is_frame = frame[0] == 0xff && frame[1] & 0xe0 == 0xe0;
    let at = PLACES.into_iter().find(|&at| is_mark(&frame[at..]))?;
    let name = at + NAME;
    let is_other = OTHERS.iter().any(|other| frame[name..].starts_with(*other));
    (is_frame && is_other).then_some(start + name as u64)
}

fn is_mark(bytes: &[u8]) -> bool {
    let is_named = bytes.starts_with(b"Info") || bytes.starts_with(b"Xing");
    is_named && bytes[4..8] == FULL
}

/// Behind the tags, when the file has some in front.
fn first_frame(film: &File) -> Option<u64> {
    let mut head = [0; 10];
    film.read_exact_at(&mut head, 0).ok()?;
    if !head.starts_with(b"ID3") {
        return Some(0);
    }
    // Seven bits in each byte.
    let size = head[6..]
        .iter()
        .fold(0, |all, &byte| all << 7 | u64::from(byte & 0x7f));
    Some(10 + size)
}

/// Write the name of LAME over the other one, as far as it lies in these bytes, which stand at
/// `offset` in the file.
pub fn rename(name: Option<u64>, offset: u64, bytes: &mut [u8]) {
    let Some(name) = name else { return };
    for (place, letter) in (name..).zip(LAME) {
        let at = place
            .checked_sub(offset)
            .and_then(|at| usize::try_from(at).ok());
        if let Some(byte) = at.and_then(|at| bytes.get_mut(at)) {
            *byte = letter;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    /// A file without a name in a folder, with these bytes.
    fn file(bytes: &[u8]) -> File {
        static NUMBER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let number = NUMBER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let name = format!("beonux-video-marks-{}-{number}", std::process::id());
        let place = std::env::temp_dir().join(name);
        let mut options = File::options();
        let options = options.read(true).write(true).create_new(true);
        let mut file = options.open(&place).unwrap();
        std::fs::remove_file(&place).unwrap();
        file.write_all(bytes).unwrap();
        file
    }

    /// The first frame of an MP3 file, with the mark at `at` and this name.
    fn frame(at: usize, mark: &[u8; 4], name: &[u8; 4]) -> Vec<u8> {
        let mut frame = vec![0; 200];
        frame[..2].copy_from_slice(&[0xff, 0xfb]);
        frame[at..at + 4].copy_from_slice(mark);
        frame[at + 7] = 15;
        frame[at + NAME..at + NAME + 4].copy_from_slice(name);
        frame
    }

    #[test]
    fn the_name_of_ffmpeg_is_found_in_every_kind_of_frame() {
        for at in PLACES {
            let wanted = Some((at + NAME) as u64);
            assert_eq!(other_name(&file(&frame(at, b"Info", b"Lavc"))), wanted);
            assert_eq!(other_name(&file(&frame(at, b"Xing", b"Lavf"))), wanted);
        }
        let tags = [b"ID3\x04\0\0\0\0\x01\x02".as_slice(), &[7; 130]].concat();
        let tagged = [tags, frame(21, b"Info", b"Lavc")].concat();
        assert_eq!(other_name(&file(&tagged)), Some(140 + 21 + 120));
    }

    #[test]
    fn everything_else_keeps_its_name() {
        let right = frame(36, b"Info", b"Lavc");
        let mut few = right.clone();
        few[36 + 7] = 7;
        let mut no_frame = right.clone();
        no_frame[0] = 0;
        let all = [
            ("LAME itself", frame(36, b"Info", b"LAME")),
            ("another mark", frame(36, b"VBRI", b"Lavc")),
            ("not every number", few),
            ("no frame", no_frame),
            ("a cut frame", right[..100].to_vec()),
            ("a cut head", right[..5].to_vec()),
            (
                "tags that go on for ever",
                b"ID3\x04\0\0\x7f\x7f\x7f\x7f".to_vec(),
            ),
        ];
        for (what, bytes) in all {
            assert_eq!(other_name(&file(&bytes)), None, "{what}");
        }
    }

    #[test]
    fn the_name_changes_also_when_it_comes_in_two_pieces() {
        let mut bytes = *b"..Lavc..";
        let (first, second) = bytes.split_at_mut(4);
        rename(Some(102), 100, first);
        rename(Some(102), 104, second);
        assert_eq!(&bytes, b"..LAME..");
        rename(Some(3), 100, &mut bytes);
        rename(None, 0, &mut bytes);
        assert_eq!(&bytes, b"..LAME..", "it lies elsewhere");
    }
}
