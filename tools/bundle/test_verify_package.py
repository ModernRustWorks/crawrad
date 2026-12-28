#!/usr/bin/env python3
"""Unit tests for tools/bundle/verify_package.py.

A gate that cannot fail is worse than no gate, so every test here builds a
WRONG release tree and demands that the gate reject it. The two defects that
actually shipped -- the AppImage with no `.DirIcon` (#147) and the app with no
`CFBundleIconFile` (#173) -- each have a test that reproduces them.
"""

from __future__ import annotations

import pathlib
import plistlib
import tempfile
import unittest

import json

import debugger
import verify_package
from verify_package import EXPECTED, FLOOR

VERSION = "9.9.9"
ADAPTER = {"file": "lldb-dap", "sha256": "", "size": 1}
HOSTS = {"windows-x64": [ADAPTER], "linux-x64": [ADAPTER], "macos-arm64": [ADAPTER]}


def verify(out: pathlib.Path, runner_os: str, version: str, hosts: dict = HOSTS) -> list[str]:
    """The gate, against a list of the debugger's files that belongs to the test."""
    listed = out / "debugger.json"
    listed.write_text(json.dumps({"release": "", "hosts": hosts}))
    kept, debugger.LIST = debugger.LIST, listed
    try:
        return verify_package.verify(out, runner_os, version, out / "bundle")
    finally:
        debugger.LIST = kept


def write(path: pathlib.Path, size: int = FLOOR + 1) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(b"\0" * size)


def good_tree(out: pathlib.Path, runner_os: str) -> None:
    """A release tree the gate must accept."""
    write(out / "bundle" / "lldb" / "lldb-dap", 4096)
    for pattern in EXPECTED[runner_os]:
        write(out / pattern.format(v=VERSION))
    if runner_os == "Linux":
        appdir = out / "CrawRAD.AppDir"
        write(appdir / "crawrad.png", 4096)
        write(appdir / ".DirIcon", 4096)
    if runner_os == "macOS":
        app = out / "dmg" / "CrawRAD.app"
        write(app / "Contents" / "Resources" / "CrawRAD.icns", 4096)
        (app / "Contents").mkdir(parents=True, exist_ok=True)
        with open(app / "Contents" / "Info.plist", "wb") as f:
            plistlib.dump({"CFBundleName": "CrawRAD", "CFBundleIconFile": "CrawRAD"}, f)


class TestAccepts(unittest.TestCase):
    def test_a_complete_release_passes_on_every_platform(self) -> None:
        for runner_os in ("Windows", "Linux", "macOS"):
            with tempfile.TemporaryDirectory() as d:
                out = pathlib.Path(d)
                good_tree(out, runner_os)
                self.assertEqual(verify(out, runner_os, VERSION), [], runner_os)

    def test_the_icon_may_be_named_with_its_extension(self) -> None:
        # Apple accepts CFBundleIconFile with or without `.icns`.
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "macOS")
            app = out / "dmg" / "CrawRAD.app"
            with open(app / "Contents" / "Info.plist", "wb") as f:
                plistlib.dump({"CFBundleIconFile": "CrawRAD.icns"}, f)
            self.assertEqual(verify(out, "macOS", VERSION), [])


class TestRefusesAMissingPackage(unittest.TestCase):
    def test_the_appimage_skipped_for_want_of_appimagetool(self) -> None:
        # package.sh exits 0 when appimagetool is absent. Green, and short a
        # package.
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "Linux")
            (out / f"CrawRAD-{VERSION}-x86_64.AppImage").unlink()
            problems = verify(out, "Linux", VERSION)
            self.assertTrue(any("AppImage is MISSING" in p for p in problems), problems)

    def test_the_msix_skipped_for_want_of_the_store_variables(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "Windows")
            (out / f"CrawRAD-{VERSION}-windows-x64.msix").unlink()
            problems = verify(out, "Windows", VERSION)
            self.assertTrue(any("msix is MISSING" in p for p in problems), problems)

    def test_the_message_lists_what_IS_there(self) -> None:
        # The failure has to be readable in a CI log without a second run.
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "Windows")
            (out / f"CrawRAD-{VERSION}-windows-x64.zip").unlink()
            problems = verify(out, "Windows", VERSION)
            self.assertTrue(any("setup.exe" in p for p in problems), problems)

    def test_a_stub_counts_as_missing(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "macOS")
            write(out / f"CrawRAD-{VERSION}-macos.dmg", 12)
            problems = verify(out, "macOS", VERSION)
            self.assertTrue(any("half-failed" in p for p in problems), problems)

    def test_an_empty_folder_fails_rather_than_passing_vacuously(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            for runner_os in ("Windows", "Linux", "macOS"):
                problems = verify(pathlib.Path(d), runner_os, VERSION)
                self.assertTrue(problems, runner_os)


class TestRefusesWhatAlreadyShippedTwice(unittest.TestCase):
    def test_the_appimage_with_no_dir_icon_147(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "Linux")
            (out / "CrawRAD.AppDir" / ".DirIcon").unlink()
            problems = verify(out, "Linux", VERSION)
            self.assertTrue(any("#147" in p for p in problems), problems)

    def test_the_appdir_with_no_source_png_147(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "Linux")
            (out / "CrawRAD.AppDir" / "crawrad.png").unlink()
            problems = verify(out, "Linux", VERSION)
            self.assertTrue(any("crawrad.png is missing" in p for p in problems))

    def test_an_empty_dir_icon_is_not_an_icon(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "Linux")
            write(out / "CrawRAD.AppDir" / ".DirIcon", 0)
            problems = verify(out, "Linux", VERSION)
            self.assertTrue(any(".DirIcon" in p for p in problems), problems)

    def test_the_app_with_no_cfbundleiconfile_173(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "macOS")
            app = out / "dmg" / "CrawRAD.app"
            with open(app / "Contents" / "Info.plist", "wb") as f:
                plistlib.dump({"CFBundleName": "CrawRAD"}, f)
            problems = verify(out, "macOS", VERSION)
            self.assertTrue(any("#173" in p for p in problems), problems)

    def test_naming_an_icon_that_is_not_there_173(self) -> None:
        # The half-fix that looks right in a diff: the plist key added, the
        # file never written.
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "macOS")
            app = out / "dmg" / "CrawRAD.app"
            (app / "Contents" / "Resources" / "CrawRAD.icns").unlink()
            problems = verify(out, "macOS", VERSION)
            self.assertTrue(any("missing or empty" in p for p in problems), problems)

    def test_the_app_missing_altogether(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "macOS")
            icns = out / "dmg" / "CrawRAD.app" / "Contents" / "Resources" / "CrawRAD.icns"
            icns.unlink()
            (out / "dmg" / "CrawRAD.app" / "Contents" / "Info.plist").unlink()
            (out / "dmg" / "CrawRAD.app" / "Contents" / "Resources").rmdir()
            (out / "dmg" / "CrawRAD.app" / "Contents").rmdir()
            (out / "dmg" / "CrawRAD.app").rmdir()
            problems = verify(out, "macOS", VERSION)
            self.assertTrue(any("built from nothing" in p for p in problems), problems)


class TestDebugger(unittest.TestCase):
    """#504: v0.1.4 shipped with no debugger, on the three platforms."""

    def test_a_package_without_the_debugger_is_refused(self) -> None:
        for runner_os in ("Windows", "Linux", "macOS"):
            with tempfile.TemporaryDirectory() as d:
                out = pathlib.Path(d)
                good_tree(out, runner_os)
                (out / "bundle" / "lldb" / "lldb-dap").unlink()
                problems = verify(out, runner_os, VERSION)
                self.assertEqual(len(problems), 1, problems)
                self.assertIn("#504", problems[0])

    def test_a_system_with_none_published_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "macOS")
            problems = verify(out, "macOS", VERSION, {"linux-x64": [ADAPTER]})
            self.assertTrue(any("#504" in p for p in problems), problems)


class TestArguments(unittest.TestCase):
    def test_an_unknown_platform_is_not_silently_a_pass(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(SystemExit) as ctx:
                verify(pathlib.Path(d), "Haiku", VERSION)
            self.assertIn("unknown runner OS", str(ctx.exception))

    def test_the_version_has_to_match_the_filenames(self) -> None:
        # A release that builds 0.1.3 while the tag says 0.1.4 must not pass.
        with tempfile.TemporaryDirectory() as d:
            out = pathlib.Path(d)
            good_tree(out, "Linux")
            self.assertTrue(verify(out, "Linux", "0.0.1"))


if __name__ == "__main__":
    unittest.main()
