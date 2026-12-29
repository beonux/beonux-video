#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Holds the number of third-party packages in each lock file.

`dependency-baseline.txt` has one line for each lock file: its path and how
many packages from a registry it names. More than that fails; fewer asks for
the new, lower number.
"""

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> int:
    wrong = 0
    for line in (ROOT / "dependency-baseline.txt").read_text().splitlines():
        if line.startswith("#") or not line.strip():
            continue
        path, most = line.split()
        packages = tomllib.loads((ROOT / path).read_text())["package"]
        count = sum(p.get("source", "").startswith("registry+") for p in packages)
        print(f"{path}: {count} third-party packages, {most} allowed")
        if count < int(most):
            print(f"  write {count} into dependency-baseline.txt")
        wrong += count != int(most)
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
