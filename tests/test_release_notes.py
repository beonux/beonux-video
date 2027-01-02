# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""scripts/release_notes.py: the text beside a release has one layout."""

import contextlib
import importlib.util
import io
import runpy
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

SCRIPT = Path(__file__).resolve().parents[1] / "scripts/release_notes.py"
SPEC = importlib.util.spec_from_file_location("release_notes", SCRIPT)
release_notes = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(release_notes)

LINES = ["* **One**: the first.", "* **Two**: the second."]
CHANGES = "# Changelog\n\n## [Unreleased]\n\n## [0.0.2] - 2027-01-02\n\n### Highlights\n\n{}\n\n### Changes\n\n- More\n\n## [0.0.1]\n"
GITHUB = """<!-- Release notes generated using configuration in .github/release.yml -->

## What's Changed
* A change by @someone in https://example.org/1

**Full Changelog**: https://example.org/compare/v0.0.1...v0.0.2
"""


class TestReleaseNotes(unittest.TestCase):
    """A release and a trial of one."""

    def setUp(self):
        """A folder with a changelog and the checksums of two files."""
        place = tempfile.TemporaryDirectory()
        self.addCleanup(place.cleanup)
        self.folder = Path(place.name)
        (self.folder / "dist").mkdir()
        (self.folder / "dist/SHA256SUMS").write_text("ab  one\ncd  two\n", encoding="utf-8")
        self.change("\n".join(LINES))

    def change(self, highlights, version="0.0.2"):
        """Write the changelog."""
        text = CHANGES.format(highlights).replace("0.0.2", version)
        (self.folder / "CHANGELOG.md").write_text(text, encoding="utf-8")

    def test_a_release_has_its_four_parts_in_order(self):
        """Highlights, changes, checksums and the link to every change, and no remark of a program."""
        self.assertEqual(
            release_notes.notes("app", "0.0.2", GITHUB, self.folder),
            "## Highlights ⭐️\n\n* **One**: the first.\n* **Two**: the second.\n\n"
            "## What's Changed\n* A change by @someone in https://example.org/1\n\n"
            "## Checksums\n\nSHA-256 of every asset attached to this release:\n\n```text\nab  one\ncd  two\n```\n\n"
            "**Full Changelog**: https://example.org/compare/v0.0.1...v0.0.2\n",
        )

    def test_a_trial_says_that_it_is_one(self):
        """GitHub knows the changes only when there is a tag."""
        said = release_notes.notes("app", "0.0.2", None, self.folder)
        self.assertIn("GitHub fills this in for a signed tag.", said)
        self.assertTrue(said.endswith("**Full Changelog**: a trial of app 0.0.2\n"))

    def test_only_a_trial_takes_highlights_without_a_version(self):
        """A release whose changelog was not finished stops."""
        self.change("\n".join(LINES), "Unreleased")
        text = (self.folder / "CHANGELOG.md").read_text(encoding="utf-8").replace("## [Unreleased]\n\n## ", "## ", 1)
        self.assertEqual(release_notes.highlights(text, "0.0.2", trial=True), LINES)
        with self.assertRaises(SystemExit):
            release_notes.highlights(text, "0.0.2", trial=False)

    def test_a_release_has_its_day(self):
        """A trial may come before the day is known."""
        text = CHANGES.format("\n".join(LINES)).replace("2027-01-02", "Unreleased")
        self.assertEqual(release_notes.highlights(text, "0.0.2", trial=True), LINES)
        with self.assertRaisesRegex(SystemExit, "has no day"):
            release_notes.highlights(text, "0.0.2", trial=False)

    def test_a_release_has_two_to_four_highlights(self):
        """One is no choice, and five are a list."""
        for many in (0, 1, 5):
            self.change("\n".join(LINES[:1] * many))
            with self.assertRaisesRegex(SystemExit, f"has {many} highlights"):
                release_notes.notes("app", "0.0.2", None, self.folder)

    def test_it_reads_what_github_wrote_from_a_file(self):
        """As scripts/release.sh calls it, with the file and without."""
        (self.folder / "changes.md").write_text(GITHUB, encoding="utf-8")
        for words, given in ((["changes.md"], GITHUB), ([], None)):
            out = io.StringIO()
            with contextlib.chdir(self.folder), contextlib.redirect_stdout(out):
                with mock.patch.object(sys, "argv", ["release_notes.py", "app", "0.0.2", *words]):
                    runpy.run_path(str(SCRIPT), run_name="__main__")
            self.assertEqual(out.getvalue(), release_notes.notes("app", "0.0.2", given, self.folder))


if __name__ == "__main__":
    unittest.main()
