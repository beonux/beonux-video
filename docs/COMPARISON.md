<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# beonux-video · other projects

| Project | Built with | Licence | What it says it does |
| :--- | :--- | :--- | :--- |
| beonux-video | Rust, GTK 4, GStreamer | MIT or Apache 2.0 | Plays one film in one window, and reads it in a locked process |
| [Showtime](https://apps.gnome.org/Showtime/) | Python, GTK 4, GStreamer | GPL 3.0 or later | Plays films with controls that fade away, other speeds, languages and subtitles |
| [Celluloid](https://celluloid-player.github.io/) | GTK 4, mpv | GPL 3.0 or later | Plays nearly every format, with playlists |
| [Haruna](https://apps.kde.org/haruna/) | Qt, mpv | GPL 3.0 or later | Also plays videos from the internet, with many settings |
| [VLC](https://www.videolan.org/vlc/) | Qt | GPL 2.0 or later, LGPL 2.1 or later | Also plays discs and streams, on many systems |

What they are built with and their licences come from the Arch Linux packages, and what they do from their own descriptions on Flathub, both read on 29 December 2026. None was tried or measured for this page.

beonux-video is not released yet.

## Make it the app for films

Choose it once under Open With in your file manager, or say so in a terminal:

```sh
xdg-mime default org.beonux.Video.desktop video/mp4 video/x-matroska video/webm video/quicktime video/x-msvideo
```

To go back, name the desktop file of the other app in the same way. Nothing is changed in your files.

## What you notice first

| You are used to | Here |
| :--- | :--- |
| Subtitles from a file | The same: `Holiday.srt` or `Holiday.fr.srt` beside `Holiday.mp4`. Rename them if they had another name |
| Subtitles that are pictures, as on a DVD or Blu-ray | Not here |
| Discs, streams and pages of the internet | Not here. Keep VLC or Haruna for them |
| The place where you stopped | It begins empty. Each player keeps its own list, and none can be brought along |
| Folders of films as a playlist | One film, one window. The start page shows the newest films in your folder Videos |
| Many settings | Four sets of colours, and no page of settings |

To go back, name the desktop file of the other player in the command above. Your films were only read.
