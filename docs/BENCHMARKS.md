<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# beonux-video · benchmarks

`make bench` does each step 10,000 times in one run, makes 31 runs and prints the middle one. The film has 30 sounds and 30 subtitles. It fails when a step is slower than its limit.

| Step | Time | Limit |
| :--- | ---: | ---: |
| Say where the film is | 2.3 ns | 200 ns |
| Say when a picture is due | 1.9 ns | 200 ns |
| Say whether it plays | 2.3 ns | 200 ns |
| Play and pause | 0.8 ns | 200 ns |
| Jump ten seconds back | 2.6 ns | 200 ns |
| Take another speed | 0.7 ns | 200 ns |
| Change the volume and mute | 0.5 ns | 200 ns |
| Choose the last of 30 sounds | 6.2 ns | 200 ns |
| Choose the last of 30 subtitles | 6.0 ns | 200 ns |
| Write a film with 60 tracks | 480 ns | 20 µs |
| Read a film with 60 tracks | 1,150 ns | 20 µs |
| Write a subtitle | 34 ns | 2 µs |
| Read a subtitle | 120 ns | 2 µs |
| Turn a jump into a note and back | 0.5 ns | 200 ns |
| Find the colours for a cover of 68 by 68 points | 0.56 ms | 3 ms |
| Make the colours of one hue | 470 ns | 5 µs |

Measured on a Ryzen AI 9 HX 370 on 29 December 2026, and the two for colours, one of them in runs of 100, on 30 December, while other work ran on the computer. With more work beside it, the same steps took up to twice as long. Times below 1 ns mean that the compiler joined several rounds into one. In the CI the limits are five times as high, because its computers are shared.

## The decoder

`make bench` also starts the decoder with the small films of the tests, 160 by 90 points. It shows what the way itself costs, and prints the middle of 15 runs.

| Step | Time | Limit |
| :--- | ---: | ---: |
| Open H.264 and show the first picture | 123 ms | 300 ms |
| Open VP9 and show the first picture | 68 ms | 300 ms |
| Open HEVC with two sounds and show the first picture | 63 ms | 300 ms |
| Jump to the middle, H.264 | 5.1 ms | 100 ms |
| All 50 pictures and the sound, H.264 | 7.1 ms | 300 ms |

`cargo run --release -p beonux-video-decoder --example listen -- FILM SECONDS` does the same with any film. With films of 3840 by 2160 in H.264, HEVC and AV1 all pictures stayed on the graphics chip. The first picture came after 45 to 55 ms, and a jump took 3 to 170 ms. In an AV1 film with a single whole picture it took 966 ms.

## The window

`make window` opens the window on a screen that nobody sees, with the small films of the tests, and prints the middle of 15 runs.

| Step | Time | Limit |
| :--- | ---: | ---: |
| Build and show an empty window | 12 ms | 300 ms |
| Open H.264, until the first picture | 259 ms | 1,000 ms |
| Open AV1, until the first picture | 200 ms | 1,000 ms |
| Open a file with sound alone, until it plays | 72 ms | 1,000 ms |
| Go to the start, until the picture | 16 ms | 300 ms |
| Press a key 100 times | 0.5 ms | 100 ms |
| Build the start page, until four films have their pictures | 304 ms | 1,500 ms |
| Copy a picture of 3840 by 2160 for GTK | 2.7 ms | 40 ms |

These were measured while other work kept the computer very busy.

With six real films, two of them in 4K, all pictures of the start page were there after 1.0 and 1.4 seconds in two runs, and the window took 85 MB of memory with them.

What a whole film costs is measured in [the architecture](ARCHITECTURE.md#measurements), with GStreamer alone.
