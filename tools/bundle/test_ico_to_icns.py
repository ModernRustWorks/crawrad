#!/usr/bin/env python3
"""Unit tests for tools/bundle/ico_to_icns.py.

#173: `CrawRAD.app` shipped with no icon at all, twice, and nothing in the
build could have said so. These tests parse the container back and check the
real product icon, so a broken `.icns` fails here rather than on a user's Dock.
"""

from __future__ import annotations

import pathlib
import struct
import unittest

from ico_to_icns import build_icns
from ico_to_png import png_frames
from test_ico_to_png import PNG_MAGIC, fake_png, ico

ROOT = pathlib.Path(__file__).resolve().parents[2]
PRODUCT_ICO = ROOT / "crates" / "crawrad-ide" / "crawrad.ico"


def parse_icns(data: bytes) -> list[tuple[str, bytes]]:
    """[(type, payload)] of an .icns, checking the header as it goes."""
    assert data[:4] == b"icns", "not an .icns"
    declared = struct.unpack(">I", data[4:8])[0]
    assert declared == len(data), f"header says {declared}, file is {len(data)}"
    out, offset = [], 8
    while offset < len(data):
        kind = data[offset : offset + 4].decode("ascii")
        size = struct.unpack(">I", data[offset + 4 : offset + 8])[0]
        assert size >= 8, f"block {kind} claims {size} bytes"
        assert offset + size <= len(data), f"block {kind} runs past the end"
        out.append((kind, data[offset + 8 : offset + size]))
        offset += size
    return out


class TestBuildIcns(unittest.TestCase):
    def test_the_container_declares_its_own_length(self) -> None:
        icns, _ = build_icns([(128, 128, fake_png(128, 128))])
        self.assertEqual(struct.unpack(">I", icns[4:8])[0], len(icns))
        self.assertEqual(icns[:4], b"icns")

    def test_each_block_carries_the_png_byte_for_byte(self) -> None:
        png = fake_png(256, 256)
        icns, _ = build_icns([(256, 256, png)])
        for kind, payload in parse_icns(icns):
            self.assertEqual(payload, png, kind)

    def test_a_256_frame_fills_both_its_slots(self) -> None:
        # ic08 is 256x256 and ic13 is 128x128@2x: the same pixels, and macOS
        # picks by display. Missing the retina slot is what makes an icon look
        # soft on every modern Mac.
        _, used = build_icns([(256, 256, fake_png(256, 256))])
        self.assertEqual({kind for kind, _ in used}, {"ic08", "ic13"})

    def test_sizes_macos_does_not_define_are_skipped(self) -> None:
        # Our .ico carries 24 and 48, which Apple has no slot for. They must be
        # dropped, not guessed into the nearest slot.
        _, used = build_icns(
            [
                (24, 24, fake_png(24, 24)),
                (48, 48, fake_png(48, 48)),
                (128, 128, fake_png(128, 128)),
            ]
        )
        self.assertEqual({kind for kind, _ in used}, {"ic07"})

    def test_nothing_but_undefined_sizes_fails_loudly(self) -> None:
        with self.assertRaises(SystemExit) as ctx:
            build_icns([(24, 24, fake_png(24, 24)), (48, 48, fake_png(48, 48))])
        self.assertIn("no frame of a size macOS defines", str(ctx.exception))

    def test_only_small_frames_fails_instead_of_shipping_a_blurry_icon(self) -> None:
        with self.assertRaises(SystemExit) as ctx:
            build_icns([(16, 16, fake_png(16, 16)), (32, 32, fake_png(32, 32))])
        self.assertIn("128px or more", str(ctx.exception))

    def test_a_non_square_frame_is_skipped(self) -> None:
        with self.assertRaises(SystemExit):
            build_icns([(64, 32, fake_png(64, 32))])


class TestProductIcon(unittest.TestCase):
    """The icon `CrawRAD.app` actually gets. If this breaks, #173 is back."""

    def test_the_product_ico_builds_an_icns_with_a_256_block(self) -> None:
        self.assertTrue(PRODUCT_ICO.is_file(), f"{PRODUCT_ICO} is missing")
        icns, used = build_icns(png_frames(PRODUCT_ICO.read_bytes()))
        blocks = parse_icns(icns)
        kinds = {kind for kind, _ in blocks}
        self.assertIn("ic08", kinds, "no 256x256 block: the Dock has nothing to draw")
        self.assertIn("ic07", kinds, "no 128x128 block")
        for kind, payload in blocks:
            self.assertTrue(payload.startswith(PNG_MAGIC), f"{kind} is not a PNG")
        self.assertEqual(len(blocks), len(used))

    def test_every_block_of_the_product_icon_is_square_and_declared_right(self) -> None:
        icns, used = build_icns(png_frames(PRODUCT_ICO.read_bytes()))
        by_kind = dict(used)
        for kind, payload in parse_icns(icns):
            width, height = struct.unpack(">II", payload[16:24])
            self.assertEqual(width, height, kind)
            self.assertEqual(width, by_kind[kind], f"{kind} holds {width}px")

    def test_an_ico_whose_frames_are_all_bmp_never_reaches_the_builder(self) -> None:
        bmp = b"\x28\x00\x00\x00" + b"\x00" * 60
        with self.assertRaises(SystemExit) as ctx:
            png_frames(ico([(256, 256, bmp)]))
        self.assertIn("no PNG frame", str(ctx.exception))


if __name__ == "__main__":
    unittest.main()
