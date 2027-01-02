# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Damage the films of the tests by chance and see that the decoder never hangs or panics.

python3 -I scripts/damage.py [SECONDS [SEED]]

Every film must end, or the decoder must say why it does not play. A film that needs too long,
or that our own code does not stand, is kept, and its name is printed.

GStreamer itself may end the process: its AV1 reader stops at an assertion for some films. That
is what the locked process is for. The window goes on and says that the film is broken.
"""

import os
import random
import subprocess
import sys
import tempfile
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LISTEN = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "release/examples/listen"
FILMS = {
    film.name: film.read_bytes()
    for film in sorted((ROOT / "decoder/tests/films").iterdir())
    if film.suffix not in {".sh", ".srt", ".license"}
}
LONGEST = 24  # seconds; the decoder itself gives up after 14


def damaged(film: bytes, by: random.Random) -> bytes:
    """The film cut, with other bytes, with a part missing, or with a part twice."""
    how, place = by.randrange(4), by.randrange(len(film))
    if how == 0:
        return film[:place]
    if how == 1:
        changed = bytearray(film)
        for _ in range(by.choice([1, 5, 40, 400])):
            changed[by.randrange(len(film))] = by.randrange(256)
        return bytes(changed)
    if how == 2:
        return film[:place] + film[place + by.randrange(1, 8000) :]
    other = by.randrange(len(film))
    return film[:place] + film[other : other + by.randrange(1, 8000)] + film[place:]


def outcome(film: Path, jumps: list[str], software: bool) -> str:
    """How the decoder took this film."""
    chips = {"LIBVA_DRIVER_NAME": "none"} if software else {}
    try:
        done = subprocess.run(  # noqa: S603
            [LISTEN, film, *jumps],
            env=os.environ | chips,
            capture_output=True,
            text=True,
            errors="replace",
            timeout=LONGEST,
        )
    except subprocess.TimeoutExpired:
        return "hangs"
    if "panicked" in done.stderr:
        return "panics"
    if done.returncode != 0:
        return "ends in GStreamer"
    return "says why" if "note 1" in done.stdout else "plays"


def attempt(folder: Path, seed: int, number: int, end: float) -> str | None:
    """Damage one film and play it. It stays when the program hangs or panics."""
    if time.monotonic() > end:
        return None
    by = random.Random(f"{seed}-{number}")  # noqa: S311
    name = by.choice(sorted(FILMS))
    film = folder / f"{number}-{name}"
    film.write_bytes(damaged(FILMS[name], by))
    jumps = [str(by.choice([0, 1, 2, 5])) for _ in range(by.randrange(3))]
    software = number % 2 == 1
    how = outcome(film, jumps, software)
    if how in {"hangs", "panics"}:
        print(f"{how}: {film} {' '.join(jumps)} software={software}", flush=True)
    else:
        film.unlink()
    return how


def count(folder: Path, seed: int, end: float) -> Counter[str]:
    """How many films ended in each way until this time."""
    counts: Counter[str] = Counter()
    number = 0
    with ThreadPoolExecutor(min(16, os.cpu_count() or 2)) as pool:
        while time.monotonic() < end:
            numbers = range(number, number + 200)
            counts.update(filter(None, pool.map(lambda one: attempt(folder, seed, one, end), numbers)))
            number += 200
    return counts


def main() -> int:
    """Play damaged films for some seconds, and fail when one of them stops the program."""
    seconds = float(sys.argv[1]) if len(sys.argv) > 1 else 60
    seed = int(sys.argv[2]) if len(sys.argv) > 2 else random.SystemRandom().randrange(10**6)
    folder = Path(tempfile.mkdtemp(prefix="beonux-damage-"))
    counts = count(folder, seed, time.monotonic() + seconds)
    print(f"seed {seed}:", ", ".join(f"{count} {how}" for how, count in counts.most_common()))
    if counts["hangs"] or counts["panics"]:
        return 1
    folder.rmdir()
    return 0


if __name__ == "__main__":
    sys.exit(main())
