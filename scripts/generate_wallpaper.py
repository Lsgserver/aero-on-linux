#!/usr/bin/env python3

import argparse
import math
import struct
import zlib
from pathlib import Path


def clamp(value: float) -> int:
    return max(0, min(255, int(round(value))))


def pixel(x: int, y: int, width: int, height: int) -> bytes:
    nx = x / max(1, width - 1)
    ny = y / max(1, height - 1)
    vertical = 1.0 - ny
    center_glow = math.exp(-((((nx - 0.68) / 0.42) ** 2 + ((ny - 0.38) / 0.55) ** 2) * 2.2))
    lower_glow = math.exp(-((((nx - 0.25) / 0.50) ** 2 + ((ny - 0.92) / 0.35) ** 2) * 2.8))
    wave = math.sin((nx * 1.7 - ny * 1.3) * math.pi)
    ribbon_center = 0.22 + nx * 0.42 + wave * 0.035
    ribbon = math.exp(-(((ny - ribbon_center) / 0.12) ** 2) * 2.0)
    fine_wave = math.sin((nx * 5.0 + ny * 3.0) * math.pi) * 2.0

    red = 5 + 12 * vertical + 24 * center_glow + 12 * lower_glow + 18 * ribbon + fine_wave
    green = 25 + 45 * vertical + 85 * center_glow + 45 * lower_glow + 65 * ribbon + fine_wave
    blue = 55 + 85 * vertical + 125 * center_glow + 90 * lower_glow + 95 * ribbon + fine_wave
    return bytes((clamp(red), clamp(green), clamp(blue)))


def png_chunk(kind: bytes, data: bytes) -> bytes:
    checksum = zlib.crc32(kind + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", checksum)


def generate_png(width: int = 1920, height: int = 1080) -> bytes:
    if width < 1 or height < 1:
        raise ValueError("width and height must be positive")

    scanlines = bytearray()
    for y in range(height):
        scanlines.append(0)
        for x in range(width):
            scanlines.extend(pixel(x, y, width, height))

    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    return b"".join((
        b"\x89PNG\r\n\x1a\n",
        png_chunk(b"IHDR", header),
        png_chunk(b"IDAT", zlib.compress(bytes(scanlines), 9)),
        png_chunk(b"IEND", b""),
    ))


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate the original Aero on Linux wallpaper")
    parser.add_argument("--output", type=Path, default=Path("assets/aero-wallpaper.png"))
    parser.add_argument("--width", type=int, default=1920)
    parser.add_argument("--height", type=int, default=1080)
    args = parser.parse_args()

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_bytes(generate_png(args.width, args.height))
    print(f"Created {args.output} ({args.width}x{args.height})")


if __name__ == "__main__":
    main()
