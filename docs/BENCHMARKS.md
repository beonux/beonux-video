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

Measured on a Ryzen AI 9 HX 370 on 29 December 2026, while other work ran on the computer. With more work beside it, the same steps took up to twice as long. Times below 1 ns mean that the compiler joined several rounds into one. In the CI the limits are five times as high, because its computers are shared.

What a whole film costs is measured in [the design](DESIGN.md#measurements), with GStreamer alone.
