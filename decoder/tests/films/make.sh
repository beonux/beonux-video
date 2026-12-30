#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: CC0-1.0
# Makes the films of the tests with ffmpeg: two seconds of 25 pictures each. Picture N is grey
# and has the light 16 + 4 N, so its light says which one it is. The first sound has 441
# swings a second, the second one 882.
set -euo pipefail
cd "$(dirname "$0")"
grey=(-f lavfi -i "color=black:s=160x90:r=25:d=2,format=yuv420p,geq=lum='16+4*N':cb=128:cr=128")
tone=(-f lavfi -i "sine=f=441:r=44100:d=2")
high=(-f lavfi -i "sine=f=882:r=44100:d=2")
x264=(-c:v libx264 -preset veryslow -pix_fmt yuv420p)
make() { ffmpeg -v error -y -bitexact "$@"; }
make "${grey[@]}" "${tone[@]}" "${x264[@]}" -c:a aac -b:a 48k h264.mp4
make "${grey[@]}" "${tone[@]}" "${high[@]}" -map 0 -map 1 -map 2 -c:v libx265 -x265-params log-level=none \
  -pix_fmt yuv420p10le -c:a ac3 -b:a 64k -metadata:s:a:0 language=fra -metadata:s:a:1 language=eng \
  -metadata:s:a:1 title=Commentary two-sounds.mkv
make "${grey[@]}" "${tone[@]}" -c:v libvpx-vp9 -c:a libopus -b:a 32k vp9.webm
make "${grey[@]}" -c:v libsvtav1 -svtav1-params "color-range=0" silent-av1.webm 2>/dev/null
make "${grey[@]}" "${tone[@]}" -c:v mpeg4 -q:v 2 -c:a libmp3lame -b:a 48k mpeg4.avi
make "${grey[@]}" "${tone[@]}" "${x264[@]}" -c:a aac -b:a 48k h264.ts
make "${grey[@]}" "${tone[@]}" -c:v mpeg2video -q:v 2 -c:a mp2 -b:a 64k mpeg2.mpg
make -display_rotation -90 -i h264.mp4 -c copy turned.mp4
make "${grey[@]}" -vf setsar=4/3 "${x264[@]}" silent-wide.mp4
make "${tone[@]}" -c:a libopus -b:a 32k sound.ogg
# Ten minutes with one picture a second, for the place where a person stops.
make -f lavfi -i "color=0x3050C0:s=160x90:r=1:d=600" "${x264[@]}" -g 10 long.mp4
make "${grey[@]}" "${tone[@]}" "${x264[@]}" -af atrim=end=1 -ar 8000 -c:a pcm_s16le short-sound.mkv
printf '1\n00:00:00,000 --> 00:00:01,000\nHello\n' >words.srt
# Subtitles in two languages, of two kinds, and a third kind in the MP4 file.
spoken=$(mktemp -d)
trap 'rm -r "$spoken"' EXIT
write() { printf '1\n00:00:00,200 --> 00:00:01,000\n%s\n\n2\n00:00:01,200 --> 00:00:01,800\n%s\n' "$1" "$2"; }
write 'Good <i>day</i>' 'Fish & chips' >"$spoken/en.srt"
write 'Bonjour' $'Deux\nrangs' >"$spoken/fr.srt"
make "${grey[@]}" "${tone[@]}" -i "$spoken/en.srt" -i "$spoken/fr.srt" -map 0 -map 1 -map 2 -map 3 \
  "${x264[@]}" -c:a aac -b:a 48k -c:s:0 srt -c:s:1 ass -metadata:s:s:0 language=eng \
  -metadata:s:s:1 language=fra -metadata:s:s:1 title=Complet subtitles.mkv
make "${grey[@]}" "${tone[@]}" -i "$spoken/en.srt" "${x264[@]}" -c:a aac -b:a 48k -c:s mov_text subtitles.mp4
# For the test of the whole system: half a minute in three stripes, red, green and blue. They
# touch every edge, so a black bar beside the film is seen. A white square crosses them.
stripes=(
  -f lavfi -i "color=0xC03030:s=640x360:r=25:d=30,drawbox=213:0:214:360:0x30A050:fill,drawbox=427:0:213:360:0x3050C0:fill"
  -f lavfi -i "color=white:s=40x40:r=25:d=30"
  -f lavfi -i "sine=f=441:r=48000:d=30,volume=0.1"
  -filter_complex "[0][1]overlay=x=20*t:y=160:shortest=1,format=yuv420p[v]" -map "[v]" -map 2)
make "${stripes[@]}" -c:v libx264 -preset veryslow -c:a aac -b:a 32k stripes.mp4
make "${stripes[@]}" -c:v libsvtav1 -c:a libopus -b:a 24k stripes.webm 2>/dev/null
