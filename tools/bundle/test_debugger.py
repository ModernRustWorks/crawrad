#!/usr/bin/env python3
"""Unit tests for tools/bundle/debugger.py, with no network."""

from __future__ import annotations

import gzip
import hashlib
import json
import tempfile
import unittest
from pathlib import Path

import debugger


class TestDebugger(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.packed = gzip.compress(b"a debugger")
        served = self.dir / "served"
        served.mkdir()
        self.asset = served / "linux-x64-lldb-dap.gz"
        self.asset.write_bytes(self.packed)
        self.list = self.dir / "debugger.json"
        entry = {
            "file": "lldb-dap",
            "sha256": hashlib.sha256(self.packed).hexdigest(),
            "size": len(self.packed),
        }
        self.list.write_text(json.dumps(
            {"release": served.as_uri() + "/", "hosts": {"linux-x64": [entry]}}))

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def install(self, host: str) -> bool:
        return debugger.install(self.dir / "lldb", self.dir / "cache", host, self.list)

    def test_the_files_reach_the_package_unpacked(self) -> None:
        self.assertTrue(self.install("linux-x64"))
        self.assertEqual((self.dir / "lldb" / "lldb-dap").read_bytes(), b"a debugger")

    def test_another_file_stops_the_bundle(self) -> None:
        self.asset.write_bytes(gzip.compress(b"another"))
        with self.assertRaises(SystemExit):
            self.install("linux-x64")
        self.assertFalse((self.dir / "lldb" / "lldb-dap").exists())

    def test_a_system_with_none_published_says_so(self) -> None:
        self.assertFalse(self.install("macos-arm64"))

    def test_the_real_list_has_the_adapter_and_its_licence(self) -> None:
        hosts = json.loads(debugger.LIST.read_text(encoding="utf-8"))["hosts"]
        for name, files in hosts.items():
            names = [f["file"] for f in files]
            self.assertIn("LICENSE.TXT", names, name)
            self.assertIn("lldb-dap.exe" if name.startswith("windows") else "lldb-dap", names)


if __name__ == "__main__":
    unittest.main()
