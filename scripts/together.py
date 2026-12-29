#!/usr/bin/python3
"""Do pictures and sound stay together when both come from another process?

together.py FILE DECODER [SECONDS]      for example: beat.mkv vah264dec 10

FILE is Matroska with H.264 and FLAC, and has a white picture and a tone at the start of each second.
One process decodes it. This one takes both from two sockets and plays the sound silently.
"""

import os
import statistics
import subprocess
import sys
import tempfile
import time

import gi

gi.require_version("Gst", "1.0")
from gi.repository import Gst

DECODE = (
    "fdsrc fd=0 ! matroskademux name=m "
    "m. ! queue ! h264parse ! {decoder} ! unixfdsink socket-path={folder}/v sync=true "
    "m. ! queue ! flacparse ! flacdec ! audioconvert ! unixfdsink socket-path={folder}/a sync=true"
)
TAKE = (
    "unixfdsrc socket-path={folder}/v ! queue ! fakesink name=v sync=true signal-handoffs=true "
    "unixfdsrc socket-path={folder}/a ! queue ! audioconvert ! audioresample ! tee name=t "
    "t. ! queue ! volume volume=0 ! pulsesink "
    "t. ! queue ! audioconvert ! audio/x-raw,format=S16LE,channels=1,rate=48000 ! "
    "fakesink name=a sync=false signal-handoffs=true"
)
STEP = 24  # samples in half a millisecond


class Starts:
    """The moments, in milliseconds, at which something begins."""

    def __init__(self):
        self.at, self.was_on, self.seen = [], False, 0.0

    def see(self, when, is_on):
        if is_on and not self.was_on:
            self.at.append(when)
        self.was_on, self.seen = is_on, when


def due(pad, buffer):
    segment = pad.get_sticky_event(Gst.EventType.SEGMENT, 0).parse_segment()
    return segment.to_running_time(Gst.Format.TIME, buffer.pts) / 1e6


def content(buffer):
    _, view = buffer.map(Gst.MapFlags.READ)
    data = bytes(view.data)
    buffer.unmap(view)
    return data


def listen(player, flashes, tones, delays):
    def picture(_, buffer, pad):
        when = due(pad, buffer)
        delays.append((player.get_clock().get_time() - player.get_base_time()) / 1e6 - when)
        flashes.see(when, content(buffer)[1000] > 128)

    def sound(_, buffer, pad):
        when, samples = due(pad, buffer), memoryview(content(buffer)).cast("h")
        for start in range(0, len(samples), STEP):
            tones.see(when + start / 48, max(map(abs, samples[start : start + STEP])) > 3000)

    player.get_by_name("v").connect("handoff", picture)
    player.get_by_name("a").connect("handoff", sound)


def wait_for(folder):
    for _ in range(60):
        if os.path.exists(f"{folder}/v") and os.path.exists(f"{folder}/a"):
            return
        time.sleep(0.05)
    sys.exit("the decoder did not start")


def report(flashes, tones, delays, seconds):
    # Sound arrives before its picture is shown, so tones after the last picture have no partner yet.
    paired = [t for t in tones.at if t <= flashes.seen]
    apart = [min((f - t for f in flashes.at), key=abs) for t in paired]
    print(f"tones without a picture at the end: {len(tones.at) - len(paired)}, white pictures: {len(flashes.at)}")
    steady = delays[60:]
    usual = statistics.median(steady)
    used = os.times()
    print(f"beats: {len(apart)}, picture minus sound: first {apart[0]:.1f} ms, later at most {max(map(abs, apart[1:])):.1f} ms")
    print(
        f"pictures: {len(delays)}, usual delay {usual:.1f} ms, after the first second "
        f"at most {max(steady) - usual:.1f} ms later than usual"
    )
    print(f"this process: {100 * (used.user + used.system) / seconds:.0f} % of one core")


def main(path, decoder, seconds="10"):
    Gst.init(None)
    flashes, tones, delays = Starts(), Starts(), []
    with tempfile.TemporaryDirectory() as folder, open(path, "rb") as film:
        words = DECODE.format(decoder=decoder, folder=folder).split()
        with subprocess.Popen(["gst-launch-1.0", "-q", *words], stdin=film) as other:
            wait_for(folder)
            player = Gst.parse_launch(TAKE.format(folder=folder))
            listen(player, flashes, tones, delays)
            player.set_state(Gst.State.PLAYING)
            wrong = player.get_bus().timed_pop_filtered(int(seconds) * Gst.SECOND, Gst.MessageType.ERROR)
            player.set_state(Gst.State.NULL)
            other.terminate()
    if wrong:
        sys.exit(wrong.parse_error()[0].message)
    report(flashes, tones, delays, int(seconds))


main(*sys.argv[1:])
