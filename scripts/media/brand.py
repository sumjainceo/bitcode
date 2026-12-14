#!/usr/bin/env python3
"""Generates the README banner, social preview and stack strip.

    python scripts/media/brand.py
"""
import sys
from pathlib import Path

import cairocffi as cairo

sys.path.insert(0, str(Path(__file__).parent))
from render import ORANGE, BLACK, wordmark, text, rrect  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]


def banner(path, W, H, scale=1.0):
    s = cairo.ImageSurface(cairo.FORMAT_ARGB32, W, H)
    c = cairo.Context(s)
    c.set_source_rgb(*ORANGE)
    c.paint()
    # faint hex-digit field
    c.select_font_face("DejaVu Sans Mono")
    c.set_font_size(15 * scale)
    c.set_source_rgba(0, 0, 0, 0.045)
    import random
    rnd = random.Random(21)
    for y in range(int(24 * scale), H, int(26 * scale)):
        c.move_to(0, y)
        c.show_text("".join(rnd.choice("0123456789abcdef ") for _ in range(int(W / (9 * scale)))))
    # left accent bars
    wordmark(c, W / 2, H * 0.42, W * 0.48)
    text(c, "Solana tokens, encrypted to Bitcoin keys.", W / 2, H * 0.74, 34 * scale, BLACK, bold=True, align="center")
    text(c, "BITCOIN-SIGNED ISSUANCE   ·   BTC-KEY ENCRYPTED BALANCES   ·   BTC PAIRS   ·   BITCOIN ANCHORING",
         W / 2, H * 0.84, 15 * scale, (0.22, 0.09, 0.0), bold=True, align="center")
    s.write_to_png(str(path))


if __name__ == "__main__":
    banner(ROOT / "assets/brand/bitcode-banner.png", 1600, 480, 1.0)
    banner(ROOT / "assets/brand/social-preview.png", 1280, 640, 0.9)
