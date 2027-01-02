# Changelog

All notable changes to this project will be documented in this file.

## [0.0.1] - Unreleased

### Highlights

* **One film, one window**: it opens a film in the shape of the film, and goes on where you stopped.
* **A locked reader**: a process of its own reads each film, and gives up your files and the network first.
* **Mouse, finger and keyboard**: every control works with all three, in light and dark, in English and French.

### Changes

- The user guide and the manual pages are there in French too. F1 opens the guide in the language of the person.
- The app is under GPL 3.0 or later, like the other apps of Beonux. Its library stays under MIT or Apache 2.0.
- The menu behind the b ends like that of every Beonux app: the user guide, which F1 opens too, "About Video Player" with the version, the licence and the website, and "Quit Video Player".
- The words of a button stay in one line where there is room.
- A long sentence on the first page takes two lines in the middle, and no longer one from edge to edge.
- The window comes also when you open the app at the moment in which it ends. Nothing came then.
- A release needs the day of its version in this file, and its tag a commit of the main branch.
- Letters follow the text size that a person chose for the desktop. Nothing is cut with the largest ones in a window of 302 points, in
  English and French: the bar was ready for it.
- The pictures of films on the first page are sharp. They were made for a smaller place.
- Without a graphics card no grey haze lies around the bar.
- The window comes after a second where the portal of the desktop does not answer. It did not come at all there.
- The end of a film is told even when the part that says so was missed once. The film would have been called broken after four seconds, or have
  stood at its last picture.
- The bar fits a quarter of a small screen, 304 wide. Its buttons were cut off at both ends there, and the line had no length. The time now
  stands above the buttons where one row has no room for all. A name of which nobody can read a word is left out.
- What Audio Player uses on a Mac now follows light and dark there, and the control centre shows the cover.
- After a jump into the last second, a song or film no longer goes silent when you jump back. Subtitles out of order do not end a film.
- Quiet text by night and the accent by day are a shade clearer, so words reach 7 to 1 under the pointer too.
- The media keys and the control centre of macOS reach a player too. Audio Player for the Mac uses that.
- The decoder and the rules of playing also build on a Mac, for Audio Player. Video Player itself is for Linux.
- `make uninstall` takes away each file by its name, and a folder only when it is empty.
- A release has its list of parts as CycloneDX too, beside SPDX. Tests hold the text of a release, both lists and the form of the pages.
- Films also play on Fedora, which keeps the parts of GStreamer in `/usr/lib64`: the locked process may read that folder.
- [COMPARISON.md](docs/COMPARISON.md) has the steps for people who come from another player.
- CI checks the form of every page.
- `make install` takes a `PREFIX`, and `make uninstall` takes everything away again.
- A release is described in the layout of the organisation: highlights, changes, checksums. Each package is built, installed,
  used and taken away on Ubuntu, Fedora and Arch Linux before a release.
- `KEYS.asc` has the owner's keys, and `docs/VERIFYING.md` says how to check a commit, a tag and a file with them.
- bash, fish and zsh offer the options on Tab.
- `docs/DEPENDENCIES.md` gives the reason for each package from elsewhere, and `make dependencies` fails when one has none. A security
  report gets an answer within 14 days.
- The check for functions that are hard to read measures every Rust and Python file that git knows. It had a list of folders.
- Add the design.
- Add the state of playing: place, speed, volume, and the choice of sound and subtitles.
- Add the messages between the window and the decoder: the film with its tracks, subtitles, wishes and troubles.
- Add the decoder: a locked process that reads one film with GStreamer and hands over its pictures and its sound.
- Add songs to the decoder, for Audio Player: sound alone, without a device, and exact at both ends.
- Add the entry of Video Player for the menu and for a click on a film: MP4, M4V, MOV, MKV, WebM, OGV, MPEG, TS and AVI.
- Add the window, Video Player: it opens a film and plays it with its sound, with play, pause, jump, volume, speed and full screen, by mouse, touch and keyboard, in the shape of the film, with the screen kept on while it plays, in light and dark, in English and French.
- Let the media keys and the lock screen reach the film.
- Choose another sound, and subtitles from the film or from a file beside it.
- Give the window whole pixels on a screen with a scale such as 1.5, where a dark line was at its right edge.
- Add sets of colours for the whole window, for both players: Amber, Paper, Meadow, and one from the cover of an album.
- Give both players one frame: the Beonux symbol at the top left opens the menu, full screen is at the top right, and one bar is below. The menu opens a film, and has the sounds and subtitles and the colours.
- Give Audio Player what its menu needs: lines that stay open, and colours that follow the cover and the desktop.
- Go on with a film where a person stopped. The list of the last 100 films has no names.
- Add the start page: the films to go on with, with what is left of each, and the newest ones in the folder Videos. One line in the menu empties the list of places.
- Make the start page hold up: no line of the menu takes a playing film away, a full folder and a slow disk hide nothing, and what a person has hidden stays hidden.
- Keep the small player dark over a film, by day as well.
- Add the small player: one press, or I, shrinks the window to its film, and one press brings it back in the size that it had.
- Let Rust 1.85 build the library, the version of Debian Stable.
- Add a manual, a manual page, a threat model, recipes for Arch and Debian, and a release on trial with a list of its parts.
- A jump at the moment the decoder has ended stops the film and takes the controls away at once. The film counted as playing until the next news.
- Take buttons, lists and their symbols from the sheet that all Beonux apps share: words stand in corners of 8, one symbol in a circle, and a control that is off or pressed looks so.
- Show a button that has words without a symbol beside them, and let the speed stand in corners like other words.
- Make play in the bar as large as the buttons beside it. In the small player, which is there for it, it is 55 to see and to touch.
- Set small headings in the font of the text. The font of titles is for large words.
- Keep a little room between a knob at its end and the time beside it, and let the pressed knob and the pressed film look so.
- Never write over a list of places that is there and cannot be read. It counted as empty, and the next film replaced it.
- Take every size from the golden steps: the names below the films are 13 and not 15, and the menu is 233 wide.
- Look again at a film on the start page that was too slow for its picture, once the others have theirs. On a computer with much to do it stayed without one.
