#!/usr/bin/env python3
"""Put the debugger CrawRAD publishes in the package.

`crates/crawrad-project/debugger.json` is the one list of its files, read here and by
Check Environment in the IDE. Each file is downloaded once, checked against the SHA-256
of the list and unpacked. A package with no debugger is what issue #504 was: when the
list has files for this system and one cannot be had, the bundle stops.
"""

from __future__ import annotations

import gzip
import hashlib
import json
import platform
import sys
import urllib.request
from pathlib import Path

LIST = Path(__file__).resolve().parents[2] / "crates" / "crawrad-project" / "debugger.json"


def host() -> str:
    system = {"Windows": "windows", "Linux": "linux", "Darwin": "macos"}[platform.system()]
    arm = platform.machine().lower() in ("arm64", "aarch64")
    return f"{system}-{'arm64' if arm else 'x64'}"


def install(folder: Path, cache: Path, name: str | None = None, listed: Path = LIST) -> bool:
    """True when the debugger is in `folder`; False when none is published for `name`."""
    name = name or host()
    published = json.loads(listed.read_text(encoding="utf-8"))
    files = published["hosts"].get(name)
    if not files:
        print(f"  debugger: NONE is published for {name}", flush=True)
        return False
    folder.mkdir(parents=True, exist_ok=True)
    cache.mkdir(parents=True, exist_ok=True)
    for f in files:
        asset = f"{name}-{f['file']}.gz"
        packed = cache / asset
        if not packed.is_file() or digest(packed) != f["sha256"]:
            with urllib.request.urlopen(published["release"] + asset) as answer:
                packed.write_bytes(answer.read(f["size"] + 1))
        if digest(packed) != f["sha256"]:
            packed.unlink()
            sys.exit(f"bundle: {asset} is not the published file")
        target = folder / f["file"]
        target.write_bytes(gzip.decompress(packed.read_bytes()))
        target.chmod(0o755)
    print(f"  debugger: {len(files)} files for {name}", flush=True)
    return True


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()
