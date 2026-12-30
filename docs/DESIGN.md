<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Design of beonux-video

Video Player plays one film in one window. It opens a file from Files, from another app or from its own button, and it starts to play at once.

This page says what will be built. Steps 1 to 4 exist: the state of playing, the messages between the window and the decoder, the decoder, and the window. The measurements at the end were made with GStreamer alone, before any code; those of the decoder are in [the benchmarks](BENCHMARKS.md).

## What must hold

1. The window never reads a film. A separate process does, and it can reach nothing but that film and the graphics chip.
2. A damaged film can stop that process, never the window.
3. The place in a film never lies outside the film.
4. Everything works by mouse, by touch and by keyboard. Each control is at least 44 by 44 pixels.
5. The app sends nothing to the internet.

## How it is built

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 48, "rankSpacing": 76}}}%%
flowchart TB
    FILE["<b>The film</b><br/>opened once, only to read"]:::storage
    WINDOW["<b>Window</b><br/>GTK 4, controls, subtitles, sound"]:::ingress
    DECODER["<b>Decoder</b><br/>GStreamer, locked in"]:::security
    CHIP["<b>Graphics chip</b>"]:::control
    SOUND["<b>Sound server</b>"]:::control
    FILE --> WINDOW
    WINDOW -->|"open file, commands"| DECODER
    DECODER -->|"pictures, sound, times, words"| WINDOW
    DECODER --> CHIP
    WINDOW --> SOUND
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef control fill:#FEF3E2,stroke:#9A4A00,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
    classDef storage fill:#EEF2F6,stroke:#334155,stroke-width:2px,color:#0F172A
```

Figure 1. How a film reaches the screen - the window opens the file and hands
it over already open, the decoder reads it and sends back finished pictures and
sound, and only the window draws and plays them.

**Legend:** blue runs as the person, green is locked in, amber belongs to the
system, grey is what is on the disk. A solid line shows who hands what to whom.

**Terms & units:** GStreamer: the parts of Linux that turn a file into pictures and
sound. GTK 4: the parts that draw a window.

### The data

A film is its open file, its name, its length, its size in pixels, and three lists: pictures, sound and subtitles, each entry with a number, a language and a name. Playing has one state: the place in the film, whether it plays, the speed, the volume, and which sound and subtitles are chosen. The app remembers two things between two starts: the colours, and where a person stopped in the last 100 films. An entry holds the size of the file, a checksum of its first and last 64 KiB, and the place, so it has no name, folder or day. The film goes on by itself from there, also under another name. A film begins from its beginning when it is shorter than five minutes, when a person stopped in its first minute, or when it was almost over: its last twentieth, at most five minutes. The list is one text file, `~/.local/share/beonux-video/places`, which only the person can read. It is written when a film is put away, and once in each minute of a film. One line in the menu empties the list, as long as no film is open.

### The decoder

The window starts one decoder for each film. It gets the film as an open file, so it needs no right to open files of the person. Before it reads the first byte it gives up the rest:

| It may | It may not |
| :--- | :--- |
| Read the open film | Open any file of the person, or write one |
| Read the GStreamer plugins and the libraries of the system, and what Linux says about the graphics chip | Start a program |
| Use the graphics chip, `/dev/dri/renderD*` | Use the network |
| Talk to its window through its own sockets | Talk to other programs, the sound server included |
| | Use the camera, the microphone or the desktop |

Landlock closes the files, and a seccomp filter closes the network and the start of programs. Both are parts of Linux. If the kernel offers no Landlock, the app says so and does not play.

The film is read by a source of our own. GStreamer's source for files opens them by name, which a locked process cannot do, and its source for open files cannot go back.

GStreamer asks the decoder which pictures and which sound a person has chosen, and nothing else is decoded. A sound that nothing on this computer can read is left out, and the rest plays. When it is the pictures, the window says that this kind of film cannot be played. Unchosen sounds get room for a gap in the times of the film, as GStreamer would otherwise wait for them for ever.

A damaged film can make the parts of GStreamer wait for each other. So the decoder counts everything that is read, decoded or handed over. It looks once a second. When nothing had moved in four looks after each other, and nobody waits for the window or the disk, it says that the film is broken. A look that comes late does not count: then the whole computer stood still, and the film is not to blame. For the start there are two more limits: ten seconds until something is there, and two seconds for the sound after the pictures, or the other way round. A jump after a trouble opens the film again.

GStreamer itself can end the process. Its AV1 reader (1.28.10) stops at an assertion for some damaged films. The window then says that the film is broken.

The sound server can also record, so the decoder never reaches it. The window plays the sound instead. It gets finished sound and has read no byte of the film.

### Pictures and sound

The decoder sends pictures and sound through the hand-over of [beonux-common](https://github.com/beonux/beonux-common), not through GStreamer's own `unixfdsink`. That one lets a process that was taken over change a picture while the window reads it. In the hand-over the window checks each size and each place before it uses them, and it never waits for the other process without a limit.

A picture takes one of two ways:

1. **It stays on the graphics chip.** The decoder hands over the open buffer, and GTK draws from it. This was tried with films in H.264, HEVC and AV1. For 4K HEVC the decoder needed 1.0 ms for each picture and the window 1.9 ms.
2. **It is copied into shared memory**, which the window can read and nobody can change any more. This is for films that the processor decodes, and for a chip whose buffers the window refuses. For the same 4K film it took 8 to 11 ms for each picture.

The second way stays open on every computer, so a picture that cannot take the first one is still shown. The film says which colours it means, and the window passes that on to GTK. Films with 10 bits for each colour, and those with high brightness (HDR), were not tried yet.

The sound goes through the same hand-over, and the window plays it with `pulsesink`. Both carry the time at which they are due, so they stay together. The clock of the sound says where the film is, so pictures follow what a person hears. The sound server gives sound out with a delay, so a film waits up to 0.3 seconds for it. If the sound does not come, stands still or has no loudspeaker, the pictures go on by the clock of the computer. A sound that ends before the film does not hold it either. Tests play films with each of these. That the ear hears the first hundredth of a second is not shown yet.

### What the two say to each other

The hand-over carries notes of one number and pieces of bytes. `src/ask` says what they mean:

| From | Message | What it holds |
| :--- | :--- | :--- |
| Decoder | The film, before the first picture, and once more when the pictures came so late that their size was not known | Length, size, how far it must be turned, at most 64 sounds and 64 subtitles, each with its number, language and name |
| Decoder | A subtitle | From when until when, and at most 2,000 bytes of plain text |
| Decoder | A trouble | Broken, unknown, empty, protected, too large, or not locked in |
| Decoder | Copies are needed | Nothing. The window cannot be shown this picture on the chip |
| Window | A jump | The place. It begins a new turn, and what belongs to the old one is dropped |
| Window | A choice | The sound, the subtitles, the speed, or copies of every picture. It counts from the next jump on, so a jump to the same place follows it |

The window reads a message completely or not at all. A size of 0 or above 16,384 points, a track number of more than 32 bits, or one byte too many ends the film with "broken". Names become one row, and signs that no eye can see are taken out.

### The window

The window takes the shape of its film, so nothing black is beside it: the film in its own size, at least as wide as the controls, and at most 78.6 % of each side of the room that the desktop gives a window on that screen. A desktop that puts windows in tiles keeps the size that a window comes with, so the window comes when its film is known, or after two seconds without one. On a screen with a scale such as 1.5 it is a little smaller, so that each side is a whole number of pixels; otherwise a dark line shows at its edge. Carried to another screen, it takes the size for that one, unless a person has chosen a size that fits there. The list of speeds and the list of sounds and subtitles open above their buttons, as high as there is room on that screen, and scroll when they are longer. While a film plays, the window asks the desktop to keep the screen on; a pause, the end or closing the window gives that back. The approved drawing holds, with one frame for both players: the film fills the window, the Beonux symbol stands at the top left with the name of the film beside it, full screen stands at the top right, and one bar below has back, play, forward, the time, the place, the length, subtitles, volume and speed. The middle of the top edge stays free, as there the desktop shows its own controls for the window. The symbol opens the menu, and so does F10: another film, the sounds and subtitles, and the colours. It always stands bare, so the film gets darker behind it. White is read there with at least 7 to 1 over any film; a test reckons that from the style. Everything goes away while the film plays and comes back with a movement, a touch or a key. It stays while the film stands still, while a list or the menu is open and while the pointer rests on something to press. Without a film the menu is always there. Many quick jumps are one for the decoder: it gets the last one when it is done with the one before.

Without a film the window shows the start page: up to three films to go on with, the one that was seen last first, and the four newest ones in the folder Videos and the folders in it, four deep and 100,000 files at most. The near folders come first, so a folder full of photos hides no film above it. What a person has hidden in the file manager stays hidden, and a home folder in the place of Videos is not searched. A film to go on with is found by its size and its checksum, so the list still holds no name. Each film has one picture, from the place where a person stopped, or from a little behind the beginning. The locked decoder reads it, one film after the other, without a sound, and ends at once; a film that needs more than three seconds shows a symbol. The pictures are drawn small, are never written to the disk, and are given back when a film opens. The search runs beside the window. Nothing is said until it is over, or for a second, so a slow disk leaves no window empty. With no film in the folder the window asks for one, as before. The page has three columns and four, in a narrower window one and two.

The small player is the same window with the film alone, 377 pixels on its longer side. A film that is very wide or very high gets 144 by 187 pixels at least, so its controls have room, and then something black is beside it. The menu, the way back and three controls lie over the film, with the line of the place at the bottom, and go when nobody moves for three seconds. They lie on dark in both themes, because a light ground looks like fog on a film. The way back gives the window the size that it had. The full screen, Escape and I lead out of it as well, and so does a film that cannot be played, because the words about it need room. Whether the small window stays above the others is for the desktop to decide: an app cannot ask for it.

When the decoder ends by itself, or a film is damaged, the window says so in the place of the film. A person can go on behind a damaged part. When the window closes, it ends the decoder.

Subtitles inside the film and `.srt` or `.vtt` files beside it are drawn by the window in the font of the desktop, as plain text, white on a dark ground of their own. The files are those with the name of the film, also with a language in it, such as `Film.fr.srt`; at most eight are offered, and 4 MB of each are read. Nothing is shown until a person chooses it, in one list with the sounds of the film. The button for that list is there when there is a choice. Subtitles that are pictures are not offered.

The style that all Beonux apps share gives its ten colours names. A set of colours (`src/tint.rs`) gives the same names other values, and `Dress` in the window lays it over every window of the program, so the layout never changes. Three sets are always the same: Amber, Paper and Meadow. One comes from the cover of an album: only its hue, the strongest of 24, while how light each colour is stands fixed in OKLCH. So text has a contrast of at least 7 to 1 with every cover; a test measures 3,600 hues in dark and light. The menu of Video Player offers our own colours and the three, and that of Audio Player the cover as well; the choice is one word in `~/.local/share/beonux-video/colours`, and all windows wear it at once. A cover without colours gives none, and the window keeps our own. Audio Player takes both parts from here.

The computer does not dim its screen or go to sleep while a film plays. The media keys and the lock screen reach the app through MPRIS 2.2. The bus knows programs and not windows, so with several films the window that was used last answers. Only files of this computer are opened that way, and a value outside its range is brought into it. Files, sleep and the rest of the desktop are asked through portals, so the app runs on other Linux desktops too.

## What it does not do

- Windows Media files (`.wmv`, `.wma`), discs with copy protection, and streams from the internet.
- A list of all films, or pictures and texts about them.
- Changing or converting films.

## Limits

Each limit becomes a check. The first three come from the measurements below, with room above them. The others are aims. The last two are checked by `make window` with small films.

| What | Limit |
| :--- | :--- |
| Decoder, 4K at 60 pictures a second in the graphics chip | 30 % of one core, 160 MB |
| Decoder, 4K at 60 pictures a second in the processor | 700 MB |
| Pictures lost in ten seconds, on a computer that is fast enough | 0 |
| Window alone | 150 MB |
| From the press to the first picture | 1 second |
| From a jump to the new picture | 300 ms |

Two limits are not kept yet. In a 4K film in AV1 with a single whole picture at its start, a jump to the end took 966 ms, as every picture before it must be decoded. In an MPEG-2 file (`.mpg`) a jump may land up to a second later than asked, as such a file has no table of its times.

## Dependencies

Approved by name on 29 December 2026: the crates `gtk4`, `gstreamer` and `gstreamer-play`, and in the image `gstreamer`, `gst-plugins-base`, `gst-plugins-good`, `gst-libav`, `gst-plugin-gtk4`, `gst-plugin-va` and `gst-plugin-dav1d`. `gst-plugins-bad-libs` comes with `gtk4`; it brings the readers of MPEG and TS files. `gst-plugin-gtk4` is no longer needed, as the window draws the pictures itself. Landlock and seccomp are called directly, in one small file with `unsafe`.

Approved later on the same day: `gstreamer-app`, `gstreamer-video` and `gstreamer-allocators`, through which finished pictures and sound come out of GStreamer. They bring seven small helper packages with them. `gstreamer-play` is not used, as it plays the sound itself. `libfuzzer-sys` is approved for the tests.

Shared parts, such as the lock, the hand-over, the bar, the look and the words, come from [beonux-common](https://github.com/beonux/beonux-common).

The oldest Rust that we promise is that of Debian Stable, now 1.85. The library keeps to it. The window and the decoder need 1.92, by a decision of the owner on 30 December 2026, until Debian Stable has that. `gtk4` 0.11 and the crates of GStreamer 0.25 ask for it. Please do not go back to `gtk4` 0.10.3, the last one for 1.85: its `connect_compute_size` hands over a wrong pointer. The window asks there how much room it has, and with 0.10.3 the tests of the window ended with a segmentation fault. Debian Stable could not build the window anyway, as it has GTK 4.18 and the window needs 4.20.

## Test files

All films for the tests are made for this repository, with a moving pattern and a tone, so nobody else holds a right in them. They are under `CC0-1.0`, two seconds long, 160 by 90 pixels, and under 40 KB each. `decoder/tests/films/make.sh` makes them. The light of each picture says its number, and each sound has its own tone, so a test sees which picture and which sound came. The list has one file for each kind of picture that plays in the table below, one with two sounds, two without sound, one with sound alone, one that is turned, and one whose points are not square. Films with subtitles follow in step 5. Damaged films are made by the tests themselves, by cutting a good one at each kilobyte and by changing bytes, and `make damage` makes thousands by chance.

## Steps

Each step ends with tests of every line, benchmarks and the proofs that belong to it. The next one starts when it is green.

1. The state of playing, without a window: place, speed, volume, choice. Lean: the place stays inside the film, and a jump lands where it was asked or at an end.
2. The words between window and decoder that the hand-over does not have yet, such as the list of sounds. The reader for them is shared, in beonux-common: fuzzed there, and Anneal shows that it never goes past what it was given. Here `make fuzz` sends it damaged films, lines and wishes.
3. The decoder, locked in, with a test for each row of "It may not".
4. The window with its bar, in light and dark, in English and French.
5. Subtitles and other sounds (done), and the list of places (done).
6. MPRIS and sleep (done), and portals.
7. The image: open each test film from Files.
8. Real computers: AMD, Intel, NVIDIA and an Intel Mac.

## Measurements

Made on 29 December 2026 on one computer: AMD Ryzen AI 9 HX 370 with Radeon 890M, Linux 7.4, GStreamer 1.28.10. Other computers will differ. Nothing was drawn on a screen, so the window will cost more than its row says.

### What plays

`scripts/measure.py --fast` played clips of six seconds. "First list" is `gst-plugins-base`, `-good`, `-libav` and `gst-plugin-gtk4`. "Now" adds `gst-plugin-va` and `gst-plugins-bad-libs`.

| File | Pictures and sound | First list | Now |
| :--- | :--- | :--- | :--- |
| MP4 | H.264, AAC | Plays | Plays, graphics chip |
| MP4 | HEVC, AAC | Plays | Plays, graphics chip |
| MKV | HEVC 10 bit, AC-3 | Plays | Plays, graphics chip |
| WebM | VP9, Opus | Plays | Plays, graphics chip |
| WebM | AV1, Opus | Sound only | Plays, graphics chip |
| AVI | MPEG-4, MP3 | Plays | Plays |
| TS | H.264, AAC | No | Plays, graphics chip |
| MPG | MPEG-2, MP2 | No | Plays |
| WMV | WMV 8, WMA | No | No |

`gst-plugin-dav1d`, for AV1 on computers whose graphics chip cannot read it, was not tried.

### What it costs

`scripts/measure.py` played eight seconds of 3840 by 2160 at 60 pictures a second, in the time of the film. No picture was lost.

| Film | Decoder | One core | Memory |
| :--- | :--- | ---: | ---: |
| H.264 | Processor, `avdec_h264` | 105 % | 428 MB |
| HEVC | Processor, `avdec_h265` | 108 % | 625 MB |
| H.264 | Graphics chip, `vah264dec` | 6 % | 78 MB |
| HEVC | Graphics chip, `vah265dec` | 5 % | 77 MB |
| AV1 | Graphics chip, `vaav1dec` | 6 % | 127 MB |

### Two processes

`scripts/two-processes.sh` handed the pictures of the same films from one process to another for five seconds, at 60 a second. No picture was lost.

| Film | Decoder | Taking the pictures |
| :--- | :--- | :--- |
| HEVC, graphics chip | 20 %, 88 MB | 1 %, 6 MB |
| AV1, graphics chip | 19 %, 103 MB | 0 %, 6 MB |
| H.264, processor | 119 %, 506 MB | 1 %, 6 MB |

### Pictures and sound together

`scripts/together.py` played a film with a white picture and a tone at the start of each second for 8 to 15 seconds. Another process decoded it, and the sound went to the sound server at volume 0. It compares the times at which both are due, not what an ear hears.

| What | Result |
| :--- | :--- |
| Picture and sound, from the second beat on | At most 0.5 ms apart, the finest step of the test |
| The first beat | Up to 12 ms, because the start of the sound was missed |
| Pictures after the first second | At most 5 ms later than usual |
| A film whose sound is 80 ms late | 80 ms, so the test notices it |

### How to repeat it

```sh
ffmpeg -f lavfi -i testsrc2=s=3840x2160:r=60:d=8 -c:v libx265 -preset ultrafast -pix_fmt yuv420p film.mkv
scripts/measure.py film.mkv
scripts/two-processes.sh film.mkv h265parse vah265dec

ffmpeg -f lavfi -i "color=black:s=1920x1080:r=60:d=20,drawbox=c=white:t=fill:enable='lt(mod(t,1),0.0999)'" \
  -f lavfi -i "aevalsrc='if(lt(mod(t,1),0.1),0.8*sin(2*PI*1000*t),0)':s=48000:d=20" \
  -c:v libx264 -pix_fmt yuv420p -c:a flac beat.mkv
scripts/together.py beat.mkv vah264dec 15
```

`GST_PLUGIN_SYSTEM_PATH_1_0` names a folder with links to the plugins that may be used, and `GST_REGISTRY_1_0` a file of its own for their list.
