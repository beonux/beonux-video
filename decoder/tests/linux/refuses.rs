// SPDX-License-Identifier: MIT OR Apache-2.0
//! Files that do not play, and windows that go.

use std::cell::Cell;
use std::fs::File;
use std::os::fd::OwnedFd;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use beonux_common::handover::hand;
use beonux_video::ask::Trouble;

use super::window::{command, open, open_bytes, open_file, path, PLACE};

/// A computer without the parts that read these.
fn without(parts: &str) -> [(&str, &str); 1] {
    [("GST_PLUGIN_FEATURE_RANK", parts)]
}

pub fn no_film() {
    assert_eq!(open("words.srt").play().unwrap_err(), Trouble::Empty);
    for bytes in [&b""[..], b"no film", &[0; 5_000]] {
        let why = open_bytes(bytes).play().unwrap_err();
        assert!(matches!(why, Trouble::Broken | Trouble::Unknown), "{why:?}");
    }
}

const AC3: &str = "avdec_ac3:NONE,a52dec:NONE,avdec_ac3_fixed:NONE,avdec_eac3:NONE";
const VP9: &str = "vavp9dec:NONE,vp9dec:NONE,avdec_vp9:NONE,v4l2vp9dec:NONE,nvvp9dec:NONE,\
    vulkanvp9dec:NONE,vp9alphadecodebin:NONE,vavp9alphadecodebin:NONE,qsvvp9dec:NONE";

pub fn unknown() {
    let parts = format!("{VP9},opusdec:NONE,avdec_opus:NONE");
    let film = File::open(path("vp9.webm")).unwrap();
    let why = open_file(film, PLACE, &without(&parts)).play().unwrap_err();
    assert_eq!(why, Trouble::Unknown);
}

pub fn half_unknown() {
    let film = File::open(path("two-sounds.mkv")).unwrap();
    let turn = open_file(film, PLACE, &without(AC3)).play().unwrap();
    assert_eq!((turn.pictures.len(), turn.sounds.len()), (50, 0));
    let film = File::open(path("vp9.webm")).unwrap();
    let why = open_file(film, PLACE, &without(VP9)).play().unwrap_err();
    assert_eq!(
        why,
        Trouble::Unknown,
        "sound in a black window says nothing"
    );
}

pub fn large() {
    let film = File::open(path("mpeg4.avi")).unwrap();
    assert_eq!(
        open_file(film, 8 * 1024, &[]).play().unwrap_err(),
        Trouble::Large
    );
}

/// Every end is right but none at all: the watch in `window.rs` ends a decoder that hangs.
pub fn damaged() {
    let whole = std::fs::read(path("h264.mp4")).unwrap();
    for end in (0..whole.len()).step_by(1024) {
        let _ = open_bytes(&whole[..end]).play();
    }
    for name in ["h264.mp4", "two-sounds.mkv", "mpeg4.avi", "h264.ts"] {
        let whole = std::fs::read(path(name)).unwrap();
        for start in 0..12 {
            let mut bytes = whole.clone();
            for place in (start * 97..bytes.len()).step_by(1_531) {
                bytes[place] ^= 0x55;
            }
            let _ = open_bytes(&bytes).play();
        }
    }
}

/// One changed byte moves the end of this film a minute away. The sound that nobody chose comes
/// to that gap first, and must not keep the others out.
pub fn gap() {
    let mut bytes = std::fs::read(path("two-sounds.mkv")).unwrap();
    assert_eq!(std::mem::replace(&mut bytes[34_613], 0x2f), 0x07);
    let turn = open_bytes(&bytes).play().unwrap();
    assert_eq!((turn.pictures.len(), turn.sounds.len()), (50, 58));
}

/// One changed byte makes every picture of this film unreadable. The window hears so at once, as
/// from GStreamer 1.24, or the sound waits only a little for the first picture and plays.
pub fn no_picture() {
    let mut bytes = std::fs::read(path("two-sounds.mkv")).unwrap();
    assert_eq!(std::mem::replace(&mut bytes[458], 0xf4), 0x09);
    let (start, sounds) = (Instant::now(), Cell::new(0));
    let count = || sounds.set(sounds.get() + 1);
    let end = open_bytes(&bytes).play_with(count);
    let took = start.elapsed();
    assert!(end.is_ok_and(|turn| turn.pictures.is_empty()) || took < Duration::from_secs(8));
    assert!(sounds.get() > 0 || took < Duration::from_millis(1_500));
}

/// The error of the turn before may be on its way when the window jumps.
pub fn jump_after() {
    let whole = std::fs::read(path("sound.ogg")).unwrap();
    // The head is whole, and there is no sound behind it.
    let mut film = open_bytes(&whole[..1_000]);
    for _ in 0..20 {
        film.jump(0);
        std::thread::sleep(Duration::from_millis(3));
    }
    assert!(film.play().is_err());
    film.jump(0);
    assert!(film.play().is_err(), "it tried again");
}

/// The words are right, and one of the five open files is missing.
pub fn too_few_files() {
    refused(&mut command(PLACE, nothing(4)), "five open files");
}

/// So many open files with nothing in them.
fn nothing(count: usize) -> Vec<OwnedFd> {
    let open = || File::open("/dev/null").unwrap().into();
    std::iter::repeat_with(open).take(count).collect()
}

/// The decoder ends at once, and says why.
fn refused(command: &mut Command, why: &str) {
    let out = command.stderr(Stdio::piped()).output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains(why), "{said}");
}

/// The files are there, and the numbers do not belong to them.
pub fn wrong_numbers() {
    refused(&mut command(PLACE, nothing(5)), "shorter");
    let mut many = Command::new(env!("CARGO_BIN_EXE_beonux-video-decoder"));
    many.args(["300", "4096"]);
    hand(&mut many, nothing(5));
    refused(&mut many, "too large");
}

pub fn alone() {
    for words in [&[][..], &["6"], &["6", "x"], &["6", "4096"]] {
        let program = env!("CARGO_BIN_EXE_beonux-video-decoder");
        let out = Command::new(program)
            .args(words)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("beonux-video-decoder: "));
    }
}

pub fn gone() {
    let mut film = open("h264.mp4");
    film.window.hear().unwrap();
    let none = beonux_common::handover::Handover::new(1, 64)
        .unwrap()
        .window;
    drop(std::mem::replace(&mut film.window, none));
    assert_eq!(film.end().code(), Some(0));
}
