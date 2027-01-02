#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Holds the number of third-party packages, and asks a reason for each direct one.

`dependency-baseline.txt` has one line for each lock file: its path and how
many packages from a registry it names. More than that fails; fewer asks for
the new, lower number.

`docs/DEPENDENCIES.md` has one row for each package that a Cargo.toml names:
| `name` | why it is there |. A missing row fails, and so does a row for a
package that is gone.
"""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else Path(__file__).parent.parent).resolve()
KINDS = ("dependencies", "dev-dependencies", "build-dependencies")


def counted() -> int:
    """How many lock files do not hold the number of the baseline."""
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
    return wrong


def named() -> set[str]:
    """Every package from elsewhere that a Cargo.toml of this repository names."""
    listed = subprocess.check_output(["git", "ls-files", "*Cargo.toml"], cwd=ROOT, text=True)
    found = set()
    for path in listed.splitlines():
        whole = tomllib.loads((ROOT / path).read_text())
        for part in [whole, whole.get("workspace", {}), *whole.get("target", {}).values()]:
            for name, asked in (pair for kind in KINDS for pair in part.get(kind, {}).items()):
                asked = {} if isinstance(asked, str) else asked
                if "path" not in asked and not asked.get("workspace"):
                    found.add(asked.get("package", name))
    return found


def explained() -> set[str]:
    """Every package with a reason in the document."""
    text = (ROOT / "docs/DEPENDENCIES.md").read_text()
    return set(re.findall(r"^\| `([\w-]+)` \| \S", text, re.MULTILINE))


def main() -> int:
    wrong = counted()
    for name in sorted(named() - explained()):
        print(f"docs/DEPENDENCIES.md gives no reason for {name}")
        wrong += 1
    for name in sorted(explained() - named()):
        print(f"docs/DEPENDENCIES.md explains {name}, which no Cargo.toml names")
        wrong += 1
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
