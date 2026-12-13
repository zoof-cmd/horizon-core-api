#!/usr/bin/env python3
"""Exercise release tag validation without touching GitHub or real manifests."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("release-notes.py").resolve()


class ReleaseNotesTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        (self.root / "mod").mkdir()
        (self.root / "mod/horizon-mod.toml").write_text('id = "test"\nversion = "0.1.0"\n[native]\n')
        (self.root / "mod/Cargo.toml").write_text('[package]\nname = "test"\nversion = "0.1.0"\n')
        (self.root / "CHANGELOG.md").write_text(
            "# Changelog\n\n## [0.1.0] - 2026-12-13\n\n### Added\n\n- One.\n\n"
            "## [0.0.9] - 2026-12-12\n\n- Older.\n"
        )

    def tearDown(self):
        self.tmp.cleanup()

    def run_notes(self, tag):
        return subprocess.run(
            [sys.executable, str(SCRIPT), tag], cwd=self.root,
            capture_output=True, text=True, check=False,
        )

    def test_extracts_only_matching_section(self):
        result = self.run_notes("v0.1.0")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("- One.", result.stdout)
        self.assertNotIn("Older", result.stdout)

    def test_rejects_invalid_or_mismatched_versions(self):
        for tag in ("v0.2.0", "0.1.0", "v0.1.0-rc1", "v01.1.0"):
            self.assertNotEqual(self.run_notes(tag).returncode, 0, tag)
        (self.root / "mod/Cargo.toml").write_text('[package]\nversion = "0.2.0"\n')
        self.assertNotEqual(self.run_notes("v0.1.0").returncode, 0)

    def test_rejects_missing_or_duplicate_changelog_section(self):
        path = self.root / "CHANGELOG.md"
        original = path.read_text()
        path.write_text("# Changelog\n")
        self.assertNotEqual(self.run_notes("v0.1.0").returncode, 0)
        path.write_text(original + "\n## [0.1.0] - 2026-12-13\n\n- Duplicate.\n")
        self.assertNotEqual(self.run_notes("v0.1.0").returncode, 0)


if __name__ == "__main__":
    unittest.main()
