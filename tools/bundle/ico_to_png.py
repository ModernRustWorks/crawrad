"""Write the largest frame of a Windows `.ico` out as a `.png`.

# Why this exists

The AppImage needs a PNG icon, and the repository has no PNG of the product
icon to give it: the icon of record is `crates/crawrad-ide/crawrad.ico`, which
`embed-resource` stamps into the executable. `installer/linux/package.sh` used
to copy a `crawrad.png` that never existed, so every AppImage ever built went
out with no icon at all.

Keeping a second PNG by hand is the mistake `scripts/msix-assets.py` was
written to undo -- the Store PNGs had drifted from the `.ico` and nobody saw
it. So this does the same thing that script does: it makes the PNG a *product
of* the `.ico`, at package time, and there is nothing to keep in step.

# Why it needs nothing installed

An `.ico` is a container. Every frame of ours is already a complete PNG
(checked: 7 frames, 16x16 to 256x256, all PNG), so the largest one is copied
out byte for byte. No Pillow, no ImageMagick -- the release runner only has to
have Python, which it already uses for the bundle.

A frame that is NOT a PNG (an old-style BMP frame) is not converted here: that
would be an image codec, and this is a file copy. It fails and says so.

    python3 scripts/ico-to-png.py crates/crawrad-ide/crawrad.ico out.png
"""

import struct
import sys


PNG_MAGIC = b"\x89PNG\r\n\x1a\x0a"


def png_frames(data):
    """Every PNG frame of an `.ico`, as [(width, height, png_bytes)].

    BMP frames are skipped: decoding one would be an image codec, and this is a
    file copy. Nothing is re-encoded -- each frame comes out byte for byte.
    """
    if len(data) < 6:
        raise SystemExit("not an .ico: file is %d bytes" % len(data))
    reserved, kind, count = struct.unpack("<HHH", data[:6])
    if reserved != 0 or kind != 1 or count == 0:
        raise SystemExit(
            "not an .ico: reserved=%d type=%d frames=%d" % (reserved, kind, count)
        )

    frames = []
    for i in range(count):
        head = 6 + i * 16
        entry = data[head : head + 16]
        if len(entry) < 16:
            raise SystemExit("truncated .ico: frame %d has no directory entry" % i)
        # The directory holds each side in ONE byte, so 256 is written as 0.
        # Read as 0, the biggest frame looks like the smallest.
        width, height = entry[0] or 256, entry[1] or 256
        size, offset = struct.unpack("<II", entry[8:16])
        frame = data[offset : offset + size]
        if len(frame) != size:
            raise SystemExit(
                "truncated .ico: frame %dx%d wants %d bytes, %d are there"
                % (width, height, size, len(frame))
            )
        if frame.startswith(PNG_MAGIC):
            frames.append((width, height, frame))

    if not frames:
        raise SystemExit(
            "no PNG frame in the .ico: all %d frames are BMP, which this does "
            "not convert" % count
        )
    return frames


def largest_png_frame(data):
    """The bytes of the biggest PNG frame in an `.ico`, and its size in px."""
    width, height, png = max(png_frames(data), key=lambda f: f[0] * f[1])
    return png, width, height


def main(argv):
    if len(argv) != 3:
        raise SystemExit("usage: ico-to-png.py <in.ico> <out.png>")
    src, dst = argv[1], argv[2]
    with open(src, "rb") as f:
        png, width, height = largest_png_frame(f.read())
    with open(dst, "wb") as f:
        f.write(png)
    print("wrote %s: %dx%d, %d bytes, from %s" % (dst, width, height, len(png), src))


if __name__ == "__main__":
    main(sys.argv)
