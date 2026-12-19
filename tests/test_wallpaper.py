import struct
import unittest
import zlib
from pathlib import Path

from scripts.generate_wallpaper import generate_png


class WallpaperTests(unittest.TestCase):
    def test_generated_png_has_valid_chunks_and_scanlines(self) -> None:
        width = 24
        height = 16
        data = generate_png(width, height)
        self.assertEqual(data[:8], b"\x89PNG\r\n\x1a\n")

        offset = 8
        chunks = []
        payloads = {}
        while offset < len(data):
            length = struct.unpack(">I", data[offset:offset + 4])[0]
            kind = data[offset + 4:offset + 8]
            payload = data[offset + 8:offset + 8 + length]
            checksum = struct.unpack(">I", data[offset + 8 + length:offset + 12 + length])[0]
            self.assertEqual(checksum, zlib.crc32(kind + payload) & 0xFFFFFFFF)
            chunks.append(kind)
            payloads[kind] = payload
            offset += length + 12

        self.assertEqual(chunks, [b"IHDR", b"IDAT", b"IEND"])
        self.assertEqual(struct.unpack(">II", payloads[b"IHDR"][:8]), (width, height))
        raw = zlib.decompress(payloads[b"IDAT"])
        self.assertEqual(len(raw), height * (1 + width * 3))
        for row in range(height):
            self.assertEqual(raw[row * (1 + width * 3)], 0)

    def test_invalid_dimensions_are_rejected(self) -> None:
        with self.assertRaises(ValueError):
            generate_png(0, 10)
        with self.assertRaises(ValueError):
            generate_png(10, 0)

    def test_checked_in_wallpaper_is_full_hd(self) -> None:
        root = Path(__file__).resolve().parent.parent
        data = (root / "assets/aero-wallpaper.png").read_bytes()
        self.assertEqual(data[:8], b"\x89PNG\r\n\x1a\n")
        self.assertEqual(struct.unpack(">II", data[16:24]), (1920, 1080))


if __name__ == "__main__":
    unittest.main()
