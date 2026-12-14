#!/usr/bin/env python3
"""Generates the README banner, social preview and stack strip.

    python scripts/media/brand.py
"""
import json
import re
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


def stack():
    icons = Path("/tmp/si/node_modules/simple-icons/icons")
    items = [("bitcoin", "Bitcoin"), ("solana", "Solana"), ("rust", "Rust"), ("typescript", "TypeScript"),
             ("nodedotjs", "Node.js"), ("pnpm", "pnpm"), ("vitest", "Vitest"), ("githubactions", "Actions")]
    cell = 120
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{cell * len(items)}" height="130" viewBox="0 0 {cell * len(items)} 130" role="img" aria-label="Built with Bitcoin, Solana, Rust, TypeScript, Node.js, pnpm, Vitest and GitHub Actions">']
    for i, (slug, label) in enumerate(items):
        svg = (icons / f"{slug}.svg").read_text()
        d = re.search(r' d="([^"]+)"', svg).group(1)
        x = i * cell + cell / 2
        out.append(f'<g transform="translate({x - 32},8)"><rect width="64" height="64" rx="16" fill="#111"/>'
                   f'<g transform="translate(16,16) scale(1.3333)"><path fill="#FE7701" d="{d}"/></g></g>')
        out.append(f'<text x="{x}" y="100" text-anchor="middle" font-family="Segoe UI,Helvetica,Arial,sans-serif" font-size="14" font-weight="600" fill="#888">{label}</text>')
    out.append("</svg>")
    (ROOT / "assets/brand/built-with.svg").write_text("\n".join(out))


if __name__ == "__main__":
    banner(ROOT / "assets/brand/bitcode-banner.png", 1600, 480, 1.0)
    banner(ROOT / "assets/brand/social-preview.png", 1280, 640, 0.9)
    stack()
