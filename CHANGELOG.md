# Changelog

All notable changes to this project will be documented in this file.

## [0.0.1] - Unreleased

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
