# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Check an installation: the files that belong there, and the decoder where the window looks."""

import re
import sys
from pathlib import Path

stage = Path(sys.argv[1])
decoder = re.search(r'const INSTALLED: &str = "/(.+)";', Path("app/src/main.rs").read_text(encoding="utf-8"))
wanted = {
    "usr/bin/beonux-video",
    decoder.group(1),
    "usr/share/applications/org.beonux.Video.desktop",
    "usr/share/licenses/beonux-video/Apache-2.0.txt",
    "usr/share/licenses/beonux-video/MIT.txt",
    "usr/share/man/man1/beonux-video.1",
}
found = {str(path.relative_to(stage)) for path in stage.rglob("*") if path.is_file()}
if found != wanted:
    raise SystemExit(f"installation: missing {sorted(wanted - found)}, not expected {sorted(found - wanted)}")
print(f"installation: {len(found)} files, the decoder is where the window looks for it")
