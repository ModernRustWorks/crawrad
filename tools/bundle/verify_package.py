"""Refuse to upload a release that is missing a package, or shipping a broken one.

# Why this exists

Two icon defects (#147 Linux, #173 macOS) went out in v0.1.0 AND v0.1.1 without
one red light. Nobody was careless at the keyboard: the build said `success`
every time, because the only thing that could have said otherwise was a line of
text inside a forty-minute log. A gate that lives in a log does not exist.

It is the same shape as the third-party notice (#146), which hid for a week:
**a check that only runs when a tag is pushed is a check nobody reads.** So this
one does not report. It exits non-zero and the release stops.

# What it refuses, and why each one

Three kinds of wrong, all of which have actually happened here:

1. **A package that is absent.** `installer/linux/package.sh` skips the AppImage
   with `exit 0` when `appimagetool` is not on PATH, and `msix.py` prints
   `MSIX skipped` when the three `STORE_*` variables are unset. Both are kind to
   a developer running the script by hand, and both would let a tag publish an
   incomplete set, green. This does not patch those skips: it checks the result,
   which catches them and anything else that forgets a file.

2. **A package that is absurdly small.** A zero-byte or near-empty installer is
   a build that half-failed. The floor is deliberately low (1 MiB): this is a
   smoke test, not a size budget, and a real size regression belongs in the
   release report.

3. **A package that exists and is broken in the way we already shipped twice.**
   The AppDir must carry a `.DirIcon` -- `appimagetool` creates it from the
   top-level `crawrad.png`, so no `.DirIcon` means no icon on Linux. The `.app`
   must name `CFBundleIconFile` in its `Info.plist` AND that file must be in
   `Contents/Resources`, because naming it is not having it.

# What it deliberately does NOT do

It does not open the AppImage or the dmg. Both are compressed images, and
reading them needs tools the runner may not have; the AppDir and the `.app` are
right there on disk, before packing, and they are what went into the image. It
does not check signatures: nothing here is signed yet, on purpose for the
`.msix`, and the dmg's signing is a decision with a cost attached.

    python3 tools/bundle/verify_package.py --version 0.1.4 --os Linux
"""

import argparse
import json
import pathlib
import plistlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import debugger  # noqa: E402

MIB = 1024 * 1024
FLOOR = 1 * MIB

# Per runner OS: the files a tag must have produced in target/installer.
EXPECTED = {
    "Windows": [
        "CrawRAD-{v}-windows-x64-setup.exe",
        "CrawRAD-{v}-windows-x64.zip",
        "CrawRAD-{v}-windows-x64.msix",
    ],
    "Linux": [
        "CrawRAD-{v}-linux-x64.tar.gz",
        "CrawRAD-{v}-x86_64.AppImage",
    ],
    "macOS": [
        "CrawRAD-{v}-macos.dmg",
    ],
}


def check_files(out: pathlib.Path, runner_os: str, version: str):
    """Every expected package is there and not a stub."""
    problems = []
    for pattern in EXPECTED[runner_os]:
        name = pattern.format(v=version)
        path = out / name
        if not path.is_file():
            there = sorted(p.name for p in out.glob("CrawRAD-*")) or ["nothing"]
            problems.append(
                "%s is MISSING.\n    %s holds: %s" % (name, out, ", ".join(there))
            )
            continue
        size = path.stat().st_size
        if size < FLOOR:
            problems.append(
                "%s is %d bytes, under the %d MiB floor: the build half-failed"
                % (name, size, FLOOR // MIB)
            )
    return problems


def check_linux_icon(out: pathlib.Path):
    """#147: no .DirIcon in the AppDir means no icon on the AppImage."""
    appdir = out / "CrawRAD.AppDir"
    if not appdir.is_dir():
        return ["%s is missing: the AppImage was built from nothing" % appdir]
    problems = []
    if not (appdir / "crawrad.png").is_file():
        problems.append(
            "%s/crawrad.png is missing: appimagetool has nothing to make the "
            "icon from (#147)" % appdir
        )
    dir_icon = appdir / ".DirIcon"
    if not dir_icon.is_file() or dir_icon.stat().st_size == 0:
        problems.append(
            "%s/.DirIcon is missing or empty: this is the AppImage with no icon "
            "that shipped in v0.1.0 and v0.1.1 (#147)" % appdir
        )
    return problems


def check_macos_icon(out: pathlib.Path):
    """#173: naming an icon is not having one, and having one is not naming it."""
    app = out / "dmg" / "CrawRAD.app"
    if not app.is_dir():
        return ["%s is missing: the dmg was built from nothing" % app]
    plist_path = app / "Contents" / "Info.plist"
    if not plist_path.is_file():
        return ["%s is missing" % plist_path]
    with open(plist_path, "rb") as f:
        plist = plistlib.load(f)
    named = plist.get("CFBundleIconFile")
    if not named:
        return [
            "Info.plist has no CFBundleIconFile: this is the app with no icon "
            "that shipped in v0.1.0 and v0.1.1 (#173)"
        ]
    stem = named[:-5] if named.endswith(".icns") else named
    icon = app / "Contents" / "Resources" / (stem + ".icns")
    if not icon.is_file() or icon.stat().st_size == 0:
        there = sorted(p.name for p in (app / "Contents" / "Resources").glob("*")) or [
            "nothing"
        ]
        return [
            "Info.plist names %r but %s is missing or empty.\n    Resources "
            "holds: %s (#173)" % (named, icon.name, ", ".join(there))
        ]
    return []


def check_debugger(bundle: pathlib.Path, runner_os: str):
    """#504: v0.1.4 went out with no debugger, and the IDE said so to whoever ran it."""
    listed = json.loads(debugger.LIST.read_text(encoding="utf-8"))["hosts"]
    prefix = {"Windows": "windows-", "Linux": "linux-", "macOS": "macos-"}[runner_os]
    names = {f["file"] for host, files in listed.items() if host.startswith(prefix) for f in files}
    if not names:
        return ["no debugger is published for %s in %s (#504)" % (runner_os, debugger.LIST.name)]
    return [
        "%s is missing or empty: whoever installs this has no debugger (#504)" % path
        for path in (bundle / "lldb" / name for name in sorted(names))
        if not path.is_file() or path.stat().st_size == 0
    ]


def verify(out: pathlib.Path, runner_os: str, version: str, bundle: pathlib.Path):
    if runner_os not in EXPECTED:
        raise SystemExit(
            "unknown runner OS %r: expected one of %s"
            % (runner_os, ", ".join(sorted(EXPECTED)))
        )
    problems = check_files(out, runner_os, version) + check_debugger(bundle, runner_os)
    if runner_os == "Linux":
        problems += check_linux_icon(out)
    if runner_os == "macOS":
        problems += check_macos_icon(out)
    return problems


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--version", required=True)
    ap.add_argument("--os", required=True, dest="runner_os", help="Windows|Linux|macOS")
    ap.add_argument(
        "--out",
        default=str(pathlib.Path(__file__).resolve().parents[2] / "target" / "installer"),
    )
    args = ap.parse_args(argv)

    out = pathlib.Path(args.out)
    bundle = out.parent / "bundle" / "CrawRAD"
    problems = verify(out, args.runner_os, args.version, bundle)

    if problems:
        print(
            "This release is NOT fit to upload (%s, %d problem(s)):"
            % (args.runner_os, len(problems)),
            file=sys.stderr,
        )
        for p in problems:
            print("  - %s" % p, file=sys.stderr)
        return 1

    names = [p.format(v=args.version) for p in EXPECTED[args.runner_os]]
    print("%s: %s present and checked" % (args.runner_os, ", ".join(names)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
