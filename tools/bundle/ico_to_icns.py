"""Build a macOS `.icns` from the frames already inside the product `.ico`.

# Why this exists

`CrawRAD.app` had **no icon at all** (#173): `installer/macos/package.sh`
created `Contents/Resources` and never wrote anything into it, and the
`Info.plist` it generates never named an icon. Unlike the AppImage (#147),
nothing even printed a warning -- there was no step that could fail, because
there was no step. Finder, the Dock and Launchpad showed the generic app icon,
in v0.1.0 and v0.1.1 both.

# Why it is derived and not committed

Same rule as `ico_to_png.py` and `scripts/msix-assets.py`: the icon of record
is `crates/crawrad-ide/crawrad.ico`, so every other form of it is a *product
of* that file, made at package time. A committed `.icns` would be a second copy
to keep in step, and the Store PNGs already proved that copies drift.

# Why it does not shell out to iconutil

`iconutil` only exists on macOS, and the packaging script has to be readable
and testable on the machine where the work happens. An `.icns` is a flat
container -- a header and a run of tagged blocks -- and each block for the
modern types holds **a PNG, byte for byte**, which is exactly what every frame
of our `.ico` already is. So this writes the container and copies the frames
in. Nothing is re-encoded, nothing is installed, and the result is unit-tested.

The macOS packaging step still asks the system to read the file back
(`sips -g pixelWidth`) before the `.dmg` is built, so a container macOS cannot
parse fails the release instead of shipping.

    python3 tools/bundle/ico_to_icns.py crates/crawrad-ide/crawrad.ico out.icns
"""

import struct
import sys

from ico_to_png import png_frames

# The `.icns` block type for a PNG of each pixel size, as Apple documents them.
# The second name of a pair is the retina slot of half the points at 2x: macOS
# picks it for a Retina display, and it is the same pixels either way.
SLOTS = {
    16: ["icp4"],
    32: ["icp5", "ic11"],  # 32x32, and 16x16@2x
    64: ["icp6", "ic12"],  # 64x64, and 32x32@2x
    128: ["ic07"],
    256: ["ic08", "ic13"],  # 256x256, and 128x128@2x
    512: ["ic09", "ic14"],  # 512x512, and 256x256@2x
    1024: ["ic10"],
}

MAGIC = b"icns"


def build_icns(frames):
    """`.icns` bytes from [(width, height, png)], skipping sizes macOS has no
    slot for (our .ico carries 24 and 48, which Apple does not define)."""
    blocks, used = [], []
    for width, height, png in sorted(frames, key=lambda f: f[0]):
        if width != height or width not in SLOTS:
            continue
        for kind in SLOTS[width]:
            blocks.append(kind.encode("ascii") + struct.pack(">I", len(png) + 8) + png)
            used.append((kind, width))

    if not used:
        raise SystemExit(
            "no frame of a size macOS defines: sizes present were %s"
            % sorted({f[0] for f in frames})
        )
    if not any(width >= 128 for _, width in used):
        # Below 128 the Dock and Finder have nothing to draw large, which is
        # the whole complaint in #173. Refuse rather than ship a blurry icon.
        raise SystemExit(
            "no frame of 128px or more: the largest was %dpx"
            % max(width for _, width in used)
        )

    body = b"".join(blocks)
    return MAGIC + struct.pack(">I", len(body) + 8) + body, used


def main(argv):
    if len(argv) != 3:
        raise SystemExit("usage: ico_to_icns.py <in.ico> <out.icns>")
    src, dst = argv[1], argv[2]
    with open(src, "rb") as f:
        frames = png_frames(f.read())
    icns, used = build_icns(frames)
    with open(dst, "wb") as f:
        f.write(icns)
    print(
        "wrote %s: %d bytes, %s, from %s"
        % (dst, len(icns), ", ".join("%s=%dpx" % u for u in used), src)
    )


if __name__ == "__main__":
    main(sys.argv)
