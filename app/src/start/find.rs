// SPDX-License-Identifier: MIT OR Apache-2.0
//! Finds the films of a person: those that go on from somewhere, and the new ones.

use std::cell::OnceCell;
use std::collections::{HashSet, VecDeque};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use beonux_video::film::Time;
use beonux_video::{Mark, Places};

use crate::window::places::mark;

/// So many films to go on with.
pub const CONTINUED: usize = 3;
/// So many new ones.
pub const NEW: usize = 4;
/// Folders lie so deep in each other at most, and hold so many files that are looked at.
const DEEP: usize = 4;
const MANY: usize = 100_000;
/// So many of the newest files are asked for a film, as each one must be opened for that.
const ASKED: usize = 1_000;
/// File managers read in this file what a person has hidden in a folder.
const HIDDEN: &str = ".hidden";
/// So much of it is read.
const LONG: u64 = 65_536;
/// What the files of films are called. The decoder says later whether they are some.
const KINDS: [&str; 12] = [
    "avi", "m2ts", "m4v", "mkv", "mov", "mp4", "mpeg", "mpg", "mts", "ogv", "ts", "webm",
];

/// The folder for films, which has another name in each language. When it was deleted, the
/// desktop names the home folder, whose films are nobody's business.
#[must_use]
pub fn folder(named: Option<PathBuf>, home: &Path) -> PathBuf {
    let named = named.filter(|folder| folder != home);
    named.unwrap_or_else(|| home.join("Videos"))
}

/// A film on the disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Film {
    /// The file.
    pub path: PathBuf,
    /// Where a person stopped in it.
    pub stopped: Option<Time>,
}

/// What the start page shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The film that was seen last comes first.
    pub continued: Vec<Film>,
    /// The newest one comes first.
    pub new: Vec<Film>,
    /// Whether a place in any film is known, also in one that is elsewhere.
    pub has_places: bool,
}

impl Found {
    /// Whether there is nothing to show.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.continued.is_empty() && self.new.is_empty()
    }
}

struct Seen {
    path: PathBuf,
    size: u64,
    since: SystemTime,
    /// Reading it takes long, so it happens once.
    mark: OnceCell<Option<Mark>>,
}

impl Seen {
    fn mark(&self) -> Option<Mark> {
        *self.mark.get_or_init(|| mark(&self.path).ok())
    }

    /// Programs in TypeScript have the names of films that a camera wrote. Such a film begins
    /// each packet with the same byte.
    fn has_packets(&self) -> bool {
        let kind = self.path.extension().unwrap_or_default();
        let kind = kind.to_ascii_lowercase();
        if !["ts", "mts", "m2ts"].iter().any(|name| kind == *name) {
            return true;
        }
        // Some write four more bytes before each packet. The name does not say who does.
        let mut head = [0; 197];
        let file = File::open(&self.path);
        let is_read = file.is_ok_and(|file| file.read_exact_at(&mut head, 0).is_ok());
        let begins = |one: usize, other: usize| head[one] == 0x47 && head[other] == 0x47;
        is_read && (begins(0, 188) || begins(4, 196))
    }
}

/// What a person has hidden in this folder.
fn hidden(folder: &Path) -> HashSet<String> {
    let file = folder.join(HIDDEN);
    let is_file = fs::metadata(&file).is_ok_and(|about| about.is_file());
    let mut names = Vec::new();
    let file = is_file.then(|| File::open(file).ok()).flatten();
    file.map(|file| file.take(LONG).read_to_end(&mut names));
    String::from_utf8_lossy(&names)
        .lines()
        .map(Into::into)
        .collect()
}

fn is_film(path: &Path) -> bool {
    let kind = path.extension().and_then(|kind| kind.to_str());
    kind.is_some_and(|kind| KINDS.contains(&kind.to_lowercase().as_str()))
}

/// The films in this folder and those below it, the near ones first, as the search ends after so
/// many files. What cannot be read is left out.
fn films(folder: &Path, many: usize) -> Vec<Seen> {
    let mut folders = VecDeque::from([(folder.to_owned(), 0)]);
    let (mut films, mut count) = (Vec::new(), 0);
    while let Some((folder, depth)) = folders.pop_front() {
        let hidden = hidden(&folder);
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            count += 1;
            if count > many {
                return films;
            }
            let name = entry.file_name();
            if is_hidden(&name, &hidden) {
                continue;
            }
            // A folder behind a link could lead back to where it began.
            let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
            if is_folder && depth < DEEP {
                folders.push_back((entry.path(), depth + 1));
            } else if is_film(&entry.path()) {
                films.extend(seen(entry.path()));
            }
        }
    }
    films
}

fn is_hidden(name: &OsStr, hidden: &HashSet<String>) -> bool {
    let is_known = |name| hidden.contains(name);
    name.as_encoded_bytes().starts_with(b".") || name.to_str().is_some_and(is_known)
}

fn seen(path: PathBuf) -> Option<Seen> {
    let about = fs::metadata(&path).ok().filter(fs::Metadata::is_file);
    about.map(|about| Seen {
        path,
        size: about.len(),
        since: about.modified().unwrap_or(SystemTime::UNIX_EPOCH),
        mark: OnceCell::new(),
    })
}

/// The film with this mark. Only a file of the same size is read.
fn known(films: &[Seen], wanted: Mark) -> Option<PathBuf> {
    let mut same = films.iter().filter(|film| film.size == wanted.size());
    let film = same.find(|film| film.mark() == Some(wanted));
    film.map(|film| film.path.clone())
}

/// Look into the folder with films. The list of places knows a film by its size and its sum.
#[must_use]
pub fn find(folder: &Path, places: &Places) -> Found {
    let mut films = films(folder, MANY);
    films.sort_by(|one, other| (other.since, &one.path).cmp(&(one.since, &other.path)));
    let continued = places.marks().filter_map(|wanted| {
        let stopped = places.place(wanted);
        known(&films, wanted).map(|path| Film { path, stopped })
    });
    let continued: Vec<_> = continued.take(CONTINUED).collect();
    let is_new = |film: &&Seen| continued.iter().all(|other| other.path != film.path);
    let new = films.iter().filter(is_new);
    let new = new.take(ASKED).filter(|film| film.has_packets()).take(NEW);
    let new = new.map(|film| Film {
        path: film.path.clone(),
        stopped: None,
    });
    Found {
        new: new.collect(),
        continued,
        has_places: places.marks().next().is_some(),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use beonux_video::film::SECOND;

    use super::*;

    /// A folder of its own with these files, each a minute older than the one before.
    fn folder(name: &str, files: &[&str]) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("beonux-{name}-{}", std::process::id()));
        for (age, file) in files.iter().enumerate() {
            let path = folder.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, file).unwrap();
            let since = SystemTime::now() - Duration::from_secs(60 * age as u64);
            File::options()
                .write(true)
                .open(path)
                .unwrap()
                .set_modified(since)
                .unwrap();
        }
        folder
    }

    fn names(films: &[Film]) -> Vec<String> {
        let name = |film: &Film| film.path.file_name().unwrap().to_string_lossy().into();
        films.iter().map(name).collect()
    }

    #[test]
    fn the_newest_films_come_first() {
        let deep = "1/2/3/4/deep.mkv";
        let deeper = "1/2/3/4/5/deeper.mkv";
        let files = [
            "notes.txt",
            ".hidden.mp4",
            deeper,
            "New.MP4",
            deep,
            "a/b.webm",
            "c.avi",
            "d.mov",
        ];
        let folder = folder("newest", &files);
        fs::create_dir(folder.join("folder.mp4")).unwrap();
        let found = find(&folder, &Places::default());
        assert_eq!(
            names(&found.new),
            ["New.MP4", "deep.mkv", "b.webm", "c.avi"]
        );
        assert!(found.continued.is_empty() && !found.is_empty());
        fs::remove_dir_all(&folder).unwrap();
        assert!(find(&folder, &Places::default()).is_empty());
    }

    #[test]
    fn a_film_goes_on_where_its_mark_is_known() {
        let folder = folder("known", &["one.mp4", "two.mp4", "six.mp4"]);
        let mut places = Places::default();
        let minutes = |count: u64| count * 60 * SECOND;
        for (name, place) in [("two.mp4", 5), ("six.mp4", 9)] {
            let mark = mark(&folder.join(name)).unwrap();
            places.note(mark, minutes(place), None);
        }
        let found = find(&folder, &places);
        // They are all of the same size, and only their sums tell them apart.
        assert_eq!(names(&found.continued), ["six.mp4", "two.mp4"]);
        assert_eq!(found.continued[0].stopped, Some(minutes(9)));
        assert_eq!(names(&found.new), ["one.mp4"]);
        fs::remove_dir_all(folder).unwrap();
    }

    /// Films of a camera that begins every packet with the same byte.
    fn packets(front: usize) -> Vec<u8> {
        let packet = [vec![0; front], vec![0x47], vec![0; 187]].concat();
        packet.repeat(2)
    }

    #[test]
    fn a_program_in_typescript_is_no_film() {
        let films = ["new.m2ts", "new.ts", "old.mts", "old.ts"];
        let files = [&["index.d.ts", "main.ts", "a.mts"][..], &films].concat();
        let folder = folder("typescript", &files);
        for film in films {
            let front = if film.starts_with("new") { 4 } else { 0 };
            fs::write(folder.join(film), packets(front)).unwrap();
        }
        let mut found = names(&find(&folder, &Places::default()).new);
        found.sort();
        assert_eq!(found, films);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_search_ends_among_many_programs() {
        let programs: Vec<_> = (0..ASKED).map(|number| format!("{number}.ts")).collect();
        let files: Vec<_> = programs.iter().map(String::as_str).collect();
        let folder = folder("programs", &[&files[..], &["old.mp4"]].concat());
        assert!(find(&folder, &Places::default()).is_empty());
        fs::remove_file(folder.join("0.ts")).unwrap();
        let found = find(&folder, &Places::default());
        assert_eq!(names(&found.new), ["old.mp4"]);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn films_in_the_home_folder_are_left_alone() {
        let home = Path::new("/home/me");
        let own = PathBuf::from("/home/me/Vidéos");
        assert_eq!(super::folder(Some(own.clone()), home), own);
        for named in [Some(home.to_owned()), None] {
            assert_eq!(super::folder(named, home), home.join("Videos"));
        }
    }

    #[test]
    fn what_the_file_manager_hides_stays_hidden() {
        let folder = folder("hidden", &["Private.mp4", "Holiday.mp4", "secret/a.mp4"]);
        fs::write(folder.join(".hidden"), "Private.mp4\nsecret\n").unwrap();
        let found = find(&folder, &Places::default());
        assert_eq!(names(&found.new), ["Holiday.mp4"]);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_place_is_known_without_its_film() {
        let folder = folder("away", &["one.mp4"]);
        let mut places = Places::default();
        assert!(!find(&folder, &places).has_places);
        let away = Mark::new(9, b"a film on", b" a USB key");
        places.note(away, 5 * 60 * SECOND, None);
        let found = find(&folder, &places);
        assert!(found.has_places && found.continued.is_empty());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_film_is_read_once_for_all_places() {
        let folder = folder("once", &["one.mp4"]);
        let film = seen(folder.join("one.mp4")).unwrap();
        let first = film.mark();
        fs::remove_dir_all(folder).unwrap();
        assert!(first.is_some() && film.mark() == first);
    }

    #[test]
    fn a_full_folder_hides_no_film_near_the_top() {
        let folder = folder("endless", &["films/Near.mp4", "photos/more/Far.mp4"]);
        for photo in 0..100 {
            File::create(folder.join(format!("photos/{photo}.jpg"))).unwrap();
        }
        let near = films(&folder, 104);
        assert_eq!(near.len(), 1, "the search has an end");
        assert!(near[0].path.ends_with("films/Near.mp4"));
        assert_eq!(films(&folder, MANY).len(), 2);
        fs::remove_dir_all(folder).unwrap();
    }
}
