#!/usr/bin/python3
"""Play files without a window and say what each one costs.

measure.py [--fast] FILE...    --fast does not wait for the clock: it only shows what decodes a file.

GST_PLUGIN_SYSTEM_PATH_1_0 names the folder with the plugins that may be used.
"""

import os
import sys
import time

import gi

gi.require_version("Gst", "1.0")
from gi.repository import Gst

ENDS = Gst.MessageType.EOS | Gst.MessageType.ERROR | Gst.MessageType.ELEMENT


class Sink:
    """Counts what arrives, and when the first piece came."""

    def __init__(self, player, place, wait):
        self.count, self.first = 0, 0.0
        sink = Gst.ElementFactory.make("fakesink")
        sink.set_property("sync", wait)
        sink.set_property("signal-handoffs", True)
        sink.connect("handoff", self.count_piece)
        player.set_property(place, sink)

    def count_piece(self, *_):
        self.first = self.first or time.time()
        self.count += 1


def note_decoder(used, element):
    factory = element.get_factory()
    if factory and "Decoder" in factory.get_klass() and "bin" not in factory.get_name():
        used.add(factory.get_name())


def wait_for_end(player, seconds):
    """What went wrong, or nothing."""
    missing, end = [], time.time() + seconds
    while time.time() < end:
        message = player.get_bus().timed_pop_filtered(Gst.SECOND, ENDS)
        if not message:
            continue
        if message.type == Gst.MessageType.ELEMENT:
            about = message.get_structure()
            if about and about.get_name() == "missing-plugin":
                missing.append(str(about.get_value("name")))
            continue
        if message.type == Gst.MessageType.ERROR:
            missing.append(message.parse_error()[0].message)
        return missing
    return missing + ["no end"]


def memory():
    with open("/proc/self/smaps_rollup", encoding="ascii") as rollup:
        return next(int(line.split()[1]) for line in rollup if line.startswith("Pss:")) // 1024


def play(path, wait):
    player, used = Gst.ElementFactory.make("playbin3"), set()
    pictures = Sink(player, "video-sink", wait)
    sound = Sink(player, "audio-sink", wait)
    player.connect("deep-element-added", lambda _, __, element: note_decoder(used, element))
    player.set_property("uri", Gst.filename_to_uri(os.path.abspath(path)))
    began, busy = time.time(), time.process_time()
    player.set_state(Gst.State.PLAYING)
    wrong = wait_for_end(player, 30)
    took, busy = time.time() - began, time.process_time() - busy
    first = min((s.first for s in (pictures, sound) if s.first), default=began) - began
    print(
        f"{os.path.basename(path)}: {pictures.count} pictures, {sound.count} pieces of sound, "
        f"{' '.join(sorted(used)) or 'no decoder'}, first after {first * 1000:.0f} ms, "
        f"{100 * busy / took:.0f} % of one core, {memory()} MB" + "".join(f", {w}" for w in sorted(set(wrong)))
    )
    player.set_state(Gst.State.NULL)


def main(words):
    Gst.init(None)
    fast = words[:1] == ["--fast"]
    for path in words[fast:]:
        play(path, not fast)


main(sys.argv[1:])
