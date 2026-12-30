// SPDX-License-Identifier: MIT OR Apache-2.0
//! The subtitles of a film: those that its decoder sends, or those of a file beside it.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use beonux_video::ask::Line;
use beonux_video::film::Time;
use beonux_video::lines::{read_lines, read_text, words_at};

/// So many lines of the decoder are kept. It sends each shortly before it is due.
const KEPT: usize = 64;
/// The subtitles of the longest films have less than a tenth of this.
const LARGEST: u64 = 4 * 1024 * 1024;
/// So many files are offered.
const FILES: usize = 8;

/// The lines that may stand under the film.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Subtitles {
    lines: Vec<Line>,
    /// The number of the file that they come from.
    file: Option<usize>,
}

impl Subtitles {
    /// Those of a file. They stay, wherever a person jumps to.
    pub fn of_file(number: usize, lines: Vec<Line>) -> Self {
        let file = Some(number);
        Self { lines, file }
    }

    /// The number of their file. Nothing when the decoder sends them.
    pub fn file(&self) -> Option<usize> {
        self.file
    }

    /// One more has come from the decoder.
    pub fn add(&mut self, line: Line) {
        if self.file.is_some() {
            return;
        }
        let most = KEPT - 1;
        self.lines.drain(..self.lines.len().saturating_sub(most));
        let place = self
            .lines
            .partition_point(|other| other.shown.start <= line.shown.start);
        self.lines.insert(place, line);
    }

    /// The film goes on at another place, and the decoder sends its lines again.
    pub fn begin(&mut self) {
        if self.file.is_none() {
            self.lines.clear();
        }
    }

    /// What stands under the film at this place.
    pub fn at(&self, place: Time) -> String {
        words_at(&self.lines, place)
    }
}

/// A file with subtitles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Beside {
    /// Where it is.
    pub path: PathBuf,
    /// The language in its name, as in `Film.fr.srt`.
    pub language: Option<String>,
}

/// The files with subtitles that belong to this film: `Film.srt` and `Film.fr.srt` beside
/// `Film.mkv`.
pub fn found(film: &Path) -> Vec<Beside> {
    let folder = film.parent().and_then(|folder| folder.read_dir().ok());
    let name = film.file_stem().unwrap_or_default().to_string_lossy();
    let all = folder.into_iter().flatten().flatten();
    let mut all: Vec<Beside> = all
        .filter_map(|file| {
            let other = file.file_name().to_string_lossy().into_owned();
            let rest = other.strip_prefix(&*name)?.strip_prefix('.')?;
            let (language, kind) = rest.rsplit_once('.').unwrap_or(("", rest));
            let is_known = ["srt", "vtt"].contains(&kind.to_lowercase().as_str());
            is_known.then(|| Beside {
                path: file.path(),
                language: (!language.is_empty()).then(|| language.to_owned()),
            })
        })
        .collect();
    all.sort_by(|one, other| one.path.cmp(&other.path));
    all.truncate(FILES);
    all
}

/// The subtitles of this file. None when it cannot be read.
pub fn read(path: &Path) -> Vec<Line> {
    // Opening a pipe would wait for somebody to write into it.
    let is_file = path.metadata().is_ok_and(|about| about.is_file());
    let file = is_file.then(|| File::open(path).ok()).flatten();
    let mut bytes = Vec::new();
    let read = file.map(|file| file.take(LARGEST).read_to_end(&mut bytes));
    match read {
        Some(Ok(_)) => read_lines(&read_text(bytes)),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(start: Time, text: &str) -> Line {
        let (shown, text) = (start..start + 10, text.to_owned());
        Line { shown, text }
    }

    #[test]
    fn the_newest_lines_of_the_decoder_are_kept() {
        let mut all = Subtitles::default();
        all.add(line(5, "second"));
        all.add(line(0, "first"));
        assert_eq!(all.at(7), "first\nsecond");
        for start in 100..200 {
            all.add(line(start, "more"));
        }
        assert_eq!((all.lines.len(), all.at(7).as_str()), (KEPT, ""));
        all.begin();
        assert_eq!(all, Subtitles::default());
    }

    #[test]
    fn the_lines_of_a_file_stay() {
        let mut all = Subtitles::of_file(1, vec![line(0, "file")]);
        all.begin();
        all.add(line(0, "decoder"));
        assert_eq!((all.at(3).as_str(), all.file()), ("file", Some(1)));
    }

    #[test]
    fn a_film_has_the_files_with_its_name() {
        let folder = std::env::temp_dir().join(format!("beonux-beside-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let names = [
            "A.fr.srt", "A.SRT", "A.mkv", "A.txt", "AB.srt", "B.srt", "A.x.vtt",
        ];
        for name in names {
            std::fs::write(folder.join(name), "0:01.000 --> 0:02.000\nWords").unwrap();
        }
        let all = found(&folder.join("A.mkv"));
        let languages: Vec<_> = all.iter().map(|one| one.language.as_deref()).collect();
        assert_eq!(languages, [None, Some("fr"), Some("x")]);
        assert_eq!(read(&all[0].path)[0].text, "Words");
        assert!(read(&folder).is_empty(), "a folder");
        assert!(read(&folder.join("gone.srt")).is_empty());
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(found(&folder.join("A.mkv")).is_empty());
    }
}
