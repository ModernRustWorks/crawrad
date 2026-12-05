#!/usr/bin/env python3
"""Unit tests for tools/bundle/ico_to_png.py.

The point of these is #147: the AppImage shipped with no icon for every build
ever made, because the packager copied a file that does not exist and the error
was swallowed. The icon is now derived from the `.ico`, so these tests cover
the derivation AND the real product icon, which is what the AppImage gets.
"""

from __future__ import annotations

import pathlib
import struct
import unittest

from ico_to_png import largest_png_frame

ROOT = pathlib.Path(__file__).resolve().parents[2]
PRODUCT_ICO = ROOT / "crates" / "crawrad-ide" / "crawrad.ico"

PNG_MAGIC = b"\x89PNG\r\n\x1a\x0a"


def fake_png(width: int, height: int) -> bytes:
    """Enough of a PNG for the extractor: magic, then an IHDR with the size."""
    ihdr = struct.pack(">II", width, height) + b"\x08\x06\x00\x00\x00"
    return PNG_MAGIC + struct.pack(">I", len(ihdr)) + b"IHDR" + ihdr


def ico(frames: list[tuple[int, int, bytes]]) -> bytes:
    """An .ico holding the given (width, height, payload) frames."""
    head = struct.pack("<HHH", 0, 1, len(frames))
    offset = 6 + 16 * len(frames)
    directory, body = b"", b""
    for width, height, payload in frames:
        directory += struct.pack(
            "<BBBBHHII",
            width % 256,
            height % 256,
            0,
            0,
            1,
            32,
            len(payload),
            offset,
        )
        body += payload
        offset += len(payload)
    return head + directory + body


class TestLargestPngFrame(unittest.TestCase):
    def test_picks_the_biggest_frame_not_the_first(self) -> None:
        small, large = fake_png(16, 16), fake_png(256, 256)
        png, width, height = largest_png_frame(
            ico([(16, 16, small), (256, 256, large), (32, 32, fake_png(32, 32))])
        )
        self.assertEqual((width, height), (256, 256))
        self.assertEqual(png, large)

    def test_a_256_frame_is_recorded_as_zero_and_read_as_256(self) -> None:
        # The .ico directory holds the width in ONE byte, so 256 is stored as 0.
        # Reading it as 0 would make the biggest frame look like the smallest.
        png, width, height = largest_png_frame(
            ico([(256, 256, fake_png(256, 256)), (48, 48, fake_png(48, 48))])
        )
        self.assertEqual((width, height), (256, 256))
        self.assertTrue(png.startswith(PNG_MAGIC))

    def test_bmp_frames_are_skipped_and_png_frames_still_found(self) -> None:
        bmp = b"\x28\x00\x00\x00" + b"\x00" * 60  # a BITMAPINFOHEADER, not a PNG
        png, width, _ = largest_png_frame(
            ico([(64, 64, bmp), (32, 32, fake_png(32, 32))])
        )
        self.assertEqual(width, 32)
        self.assertTrue(png.startswith(PNG_MAGIC))

    def test_an_ico_of_only_bmp_frames_fails_loudly(self) -> None:
        bmp = b"\x28\x00\x00\x00" + b"\x00" * 60
        with self.assertRaises(SystemExit) as ctx:
            largest_png_frame(ico([(64, 64, bmp)]))
        self.assertIn("no PNG frame", str(ctx.exception))

    def test_not_an_ico_fails_loudly(self) -> None:
        with self.assertRaises(SystemExit) as ctx:
            largest_png_frame(PNG_MAGIC + b"\x00" * 32)
        self.assertIn("not an .ico", str(ctx.exception))

    def test_truncated_frame_fails_instead_of_writing_half_an_icon(self) -> None:
        data = ico([(256, 256, fake_png(256, 256))])
        with self.assertRaises(SystemExit) as ctx:
            largest_png_frame(data[:-4])
        self.assertIn("truncated", str(ctx.exception))

    def test_empty_file_fails_loudly(self) -> None:
        with self.assertRaises(SystemExit):
            largest_png_frame(b"")


class TestProductIcon(unittest.TestCase):
    """The icon the AppImage actually gets. If this breaks, #147 is back."""

    def test_the_product_ico_yields_a_png_of_at_least_256(self) -> None:
        self.assertTrue(PRODUCT_ICO.is_file(), f"{PRODUCT_ICO} is missing")
        png, width, height = largest_png_frame(PRODUCT_ICO.read_bytes())
        self.assertTrue(png.startswith(PNG_MAGIC))
        self.assertEqual(width, height)
        self.assertGreaterEqual(width, 256, "an AppImage icon wants 256x256")
        # The payload is the frame itself, so its own IHDR must agree.
        self.assertEqual(struct.unpack(">II", png[16:24]), (width, height))


if __name__ == "__main__":
    unittest.main()
