# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Which regions of the code no test reaches: regions.py FOLDER < export.json.

A generic function has a copy for each type it is used with. A region counts
as reached when one of its copies is, as llvm-cov counts lines.
"""

import json
import sys

CODE = 0


def missed(told: dict, folder: str) -> list[str]:
    """Each region without a run, as FILE:LINE:COLUMN-LINE:COLUMN."""
    runs = {}
    for function in told["data"][0]["functions"]:
        for region in function["regions"]:
            line, column, last, end, count, file, _, kind = region
            name = function["filenames"][file]
            if kind == CODE and name.startswith(folder):
                place = (name, line, column, last, end)
                runs[place] = runs.get(place, 0) + count
    return [
        f"{name}:{line}:{column}-{last}:{end}"
        for (name, line, column, last, end), count in sorted(runs.items())
        if count == 0
    ]


if __name__ == "__main__":
    places = missed(json.load(sys.stdin), sys.argv[1])
    print("\n".join(places) or "every region is reached")
    sys.exit(1 if places else 0)
