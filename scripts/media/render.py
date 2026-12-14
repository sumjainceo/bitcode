#!/usr/bin/env python3
"""Renders the Bitcode explainer film and terminal demo used in the README.

    pip install cairocffi pillow numpy
    python scripts/media/render.py            # writes assets/media/*.mp4 and *.gif

Every frame is drawn with cairo at 1280x720 / 30 fps and piped to ffmpeg,
one encoded file per scene, then joined with the concat demuxer.
"""
from __future__ import annotations

import math
import os
import random
import subprocess
import sys
import tempfile
from pathlib import Path

import cairocffi as cairo
import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets" / "media"
W, H, FPS = 1280, 720, 30

ORANGE = (254 / 255, 119 / 255, 1 / 255)
ORANGE_SOFT = (1.0, 0.62, 0.30)
BLACK = (0.05, 0.05, 0.05)
INK = (0.09, 0.09, 0.09)
CARD = (0.13, 0.13, 0.13)
LINE = (0.24, 0.24, 0.24)
WHITE = (0.96, 0.96, 0.96)
GREY = (0.60, 0.60, 0.60)
GREEN = (0.35, 0.85, 0.50)
SANS = "Fira Sans"
MONO = "DejaVu Sans Mono"


# ── helpers ────────────────────────────────────────────────────────────────
def clamp(x, a=0.0, b=1.0):
    return max(a, min(b, x))


def ease(t):
    t = clamp(t)
    return 1 - (1 - t) ** 3


def seg(t, a, b):
    return ease((t - a) / (b - a))


def rrect(c, x, y, w, h, r):
    c.new_sub_path()
    c.arc(x + w - r, y + r, r, -math.pi / 2, 0)
    c.arc(x + w - r, y + h - r, r, 0, math.pi / 2)
    c.arc(x + r, y + h - r, r, math.pi / 2, math.pi)
    c.arc(x + r, y + r, r, math.pi, 3 * math.pi / 2)
    c.close_path()


def text(c, s, x, y, size, color=WHITE, font=SANS, bold=False, italic=False, align="left", alpha=1.0):
    c.select_font_face(font, cairo.FONT_SLANT_ITALIC if italic else cairo.FONT_SLANT_NORMAL,
                       cairo.FONT_WEIGHT_BOLD if bold else cairo.FONT_WEIGHT_NORMAL)
    c.set_font_size(size)
    ext = c.text_extents(s)
    if align == "center":
        x -= ext[4] / 2
    elif align == "right":
        x -= ext[4]
    c.set_source_rgba(*color, alpha)
    c.move_to(x, y)
    c.show_text(s)
    return ext[4]


def card(c, x, y, w, h, alpha=1.0, border=LINE, fill=CARD):
    rrect(c, x, y, w, h, 14)
    c.set_source_rgba(*fill, alpha)
    c.fill_preserve()
    c.set_source_rgba(*border, alpha)
    c.set_line_width(2)
    c.stroke()


def bg_dark(c):
    c.set_source_rgb(*BLACK)
    c.paint()
    c.set_source_rgba(1, 1, 1, 0.035)
    for gx in range(0, W, 40):
        for gy in range(0, H, 40):
            c.rectangle(gx, gy, 2, 2)
    c.fill()


def header(c, step, title, t):
    a = seg(t, 0, 0.4)
    rrect(c, 60, 52, 64, 40, 10)
    c.set_source_rgba(*ORANGE, a)
    c.fill()
    text(c, step, 92, 80, 22, BLACK, bold=True, align="center", alpha=a)
    text(c, title, 142, 82, 32, WHITE, bold=True, alpha=a)
    c.set_source_rgba(*ORANGE, 0.9 * a)
    c.rectangle(60, 112, 1160 * seg(t, 0.1, 0.8), 2)
    c.fill()


def arrow(c, x1, y1, x2, y2, p, color=ORANGE):
    if p <= 0:
        return
    xe, ye = x1 + (x2 - x1) * p, y1 + (y2 - y1) * p
    c.set_source_rgb(*color)
    c.set_line_width(4)
    c.set_dash([10, 8])
    c.move_to(x1, y1)
    c.line_to(xe, ye)
    c.stroke()
    c.set_dash([])
    ang = math.atan2(y2 - y1, x2 - x1)
    c.move_to(xe, ye)
    c.line_to(xe - 16 * math.cos(ang - 0.5), ye - 16 * math.sin(ang - 0.5))
    c.line_to(xe - 16 * math.cos(ang + 0.5), ye - 16 * math.sin(ang + 0.5))
    c.close_path()
    c.fill()


def check(c, x, y, p, color=GREEN):
    if p <= 0:
        return
    c.set_source_rgb(*color)
    c.arc(x, y, 18 * ease(p), 0, 2 * math.pi)
    c.fill()
    c.set_source_rgb(*BLACK)
    c.set_line_width(4)
    c.move_to(x - 8, y)
    c.line_to(x - 2, y + 6)
    c.line_to(x + 9, y - 7)
    c.stroke()


HEX = "0123456789abcdef"


def scramble(s, p, seed):
    rnd = random.Random(seed)
    n = int(len(s) * clamp(p))
    return s[:n] + "".join(rnd.choice(HEX) for _ in range(len(s) - n))


def btc_glyph(c, x, y, r, a=1.0):
    c.set_source_rgba(*ORANGE, a)
    c.arc(x, y, r, 0, 2 * math.pi)
    c.fill()
    text(c, "B", x + r * 0.04, y + r * 0.44, r * 1.25, BLACK, bold=True, align="center", alpha=a)
    c.set_source_rgba(*BLACK, a)
    for dx in (-0.16, 0.12):
        c.rectangle(x + dx * r - r * 0.05, y - r * 0.78, r * 0.11, r * 1.56)
    c.fill()


def load_wordmark():
    im = Image.open(ROOT / "assets" / "brand" / "bitcode-logo.jpg").convert("L")
    crop = im.crop((95, 462, 1175, 770))
    alpha = 255 - np.array(crop)
    alpha = np.clip((alpha.astype(int) - 125) * 255 // 90, 0, 255).astype(np.uint8)
    h, w = alpha.shape
    rgba = np.zeros((h, w, 4), np.uint8)
    rgba[..., 3] = alpha  # premultiplied black text
    surf = cairo.ImageSurface.create_for_data(bytearray(rgba.tobytes()), cairo.FORMAT_ARGB32, w, h)
    return surf, w, h


WORDMARK = None


def wordmark(c, cx, cy, width, alpha=1.0, color=BLACK):
    global WORDMARK
    if WORDMARK is None:
        WORDMARK = load_wordmark()
    surf, w, h = WORDMARK
    s = width / w
    c.save()
    c.translate(cx - width / 2, cy - h * s / 2)
    c.scale(s, s)
    c.set_source_rgba(*color, alpha)
    c.mask_surface(surf, 0, 0)
    c.restore()


# ── film scenes ────────────────────────────────────────────────────────────
def s_intro(c, t):
    c.set_source_rgb(*ORANGE)
    c.paint()
    p = seg(t, 0.1, 1.0)
    wordmark(c, W / 2, H / 2 - 30 + 30 * (1 - p), 760 * (0.92 + 0.08 * p), alpha=p)
    a = seg(t, 1.0, 1.6)
    text(c, "Solana tokens, encrypted to Bitcoin keys.", W / 2, H / 2 + 150, 34, BLACK, bold=True, align="center", alpha=a)
    a2 = seg(t, 1.5, 2.1)
    text(c, "Bitcoin-signed issuance  ·  BTC-key encrypted balances  ·  Bitcoin anchoring", W / 2, H / 2 + 196, 21, (0.2, 0.08, 0), align="center", alpha=a2)


def s_sign(c, t):
    bg_dark(c)
    header(c, "01", "A Bitcoin key signs the issuance", t)
    a = seg(t, 0.2, 0.7)
    card(c, 80, 180, 440, 400, a)
    btc_glyph(c, 140, 240, 30, a)
    text(c, "Creator's Bitcoin wallet", 190, 236, 24, WHITE, bold=True, alpha=a)
    text(c, "bc1q…  (secp256k1)", 190, 262, 18, GREY, font=MONO, alpha=a)
    text(c, "PUBLIC KEY", 110, 320, 15, ORANGE_SOFT, bold=True, alpha=a)
    pk = "0324653eac434488002cc06b\nbfb7f10fe18991e35f9fe430\n2dbea6d2353dc0ab1c"
    for i, line in enumerate(pk.split("\n")):
        text(c, line, 110, 350 + i * 28, 20, WHITE, font=MONO, alpha=a)
    text(c, "Sign Message  →  BIP-137", 110, 520, 20, ORANGE, bold=True, alpha=seg(t, 0.8, 1.2))

    b = seg(t, 0.5, 1.0)
    card(c, 760, 180, 440, 400, b, border=ORANGE)
    text(c, "Bitcode manifest", 790, 228, 24, WHITE, bold=True, alpha=b)
    rows = [("name", "Orange Pill"), ("symbol", "OPILL"), ("supply", "1,000,000,000"), ("slot", "312,448,101"), ("digest", "1c135eb2…01ce38")]
    for i, (k, v) in enumerate(rows):
        text(c, k, 790, 280 + i * 38, 19, GREY, font=MONO, alpha=b)
        text(c, v, 920, 280 + i * 38, 19, WHITE, font=MONO, alpha=b)
    arrow(c, 530, 380, 745, 380, seg(t, 1.0, 1.6))
    sp = seg(t, 1.5, 2.5)
    text(c, "signature", 790, 500, 17, ORANGE_SOFT, bold=True, alpha=sp)
    text(c, scramble("27ad04f2194055e9923216bc", sp, int(t * 30)), 790, 530, 19, WHITE, font=MONO, alpha=sp)
    check(c, 1160, 520, seg(t, 2.4, 2.8))
    text(c, "verified on-chain via secp256k1_recover", W / 2, 640, 22, GREY, align="center", alpha=seg(t, 2.5, 2.9))


def s_issue(c, t):
    bg_dark(c)
    header(c, "02", "The token is issued on Solana", t)
    a = seg(t, 0.2, 0.7)
    card(c, 290, 170, 700, 420, a, border=ORANGE)
    # solana-ish bars
    for i, col in enumerate([(0.6, 0.27, 1.0), (0.45, 0.55, 1.0), (0.08, 0.95, 0.6)]):
        c.set_source_rgba(*col, a)
        c.save()
        c.translate(330, 220 + i * 16)
        c.transform(cairo.Matrix(1, 0, -0.35, 1, 0, 0))
        c.rectangle(0, 0, 46, 10)
        c.fill()
        c.restore()
    text(c, "SPL mint  ·  OPILL", 400, 250, 30, WHITE, bold=True, alpha=a)
    supply = int(1_000_000_000 * seg(t, 0.6, 2.0))
    text(c, "total supply", 330, 330, 18, GREY, font=MONO, alpha=a)
    text(c, f"{supply:,}", 330, 380, 52, ORANGE, bold=True, alpha=a)
    items = [
        ("creator btc key", "0324653e…dc0ab1c", 1.2),
        ("manifest digest", "1c135eb2…01ce38", 1.5),
        ("mint authority", "revoked — fixed supply", 1.9),
        ("encrypted vaults", "enabled (BCE)", 2.2),
    ]
    for i, (k, v, at) in enumerate(items):
        p = seg(t, at, at + 0.4)
        text(c, k, 330, 440 + i * 34, 19, GREY, font=MONO, alpha=p)
        text(c, v, 560, 440 + i * 34, 19, WHITE, font=MONO, alpha=p)
        check(c, 950, 433 + i * 34, p * 0.6 if p < 1 else 0.6)


def s_encrypt(c, t):
    bg_dark(c)
    header(c, "03", "Balances are encrypted to Bitcoin keys", t)
    a = seg(t, 0.2, 0.6)
    for i, (name, start, end, key) in enumerate([("Alice", 1_000_000, 750_000, "0324…ab1c"), ("Bob", 0, 250_000, "02f1…9e07")]):
        x = 90 if i == 0 else 790
        card(c, x, 190, 400, 330, a)
        btc_glyph(c, x + 50, 245, 24, a)
        text(c, f"{name}'s vault", x + 90, 240, 24, WHITE, bold=True, alpha=a)
        text(c, f"key {key}", x + 90, 266, 16, GREY, font=MONO, alpha=a)
        text(c, "on-chain ciphertext", x + 30, 320, 16, ORANGE_SOFT, bold=True, alpha=a)
        rnd = random.Random(int(t * 12) + i * 99)
        for r in range(3):
            line = "".join(rnd.choice(HEX) for _ in range(26))
            text(c, line, x + 30, 352 + r * 26, 18, (0.75, 0.75, 0.75), font=MONO, alpha=a)
        rev = seg(t, 2.4, 3.0)
        val = start if t < 1.8 else end
        text(c, "decrypted with own BTC key", x + 30, 450, 15, GREY, alpha=rev)
        text(c, f"{val:,} OPILL", x + 30, 490, 30, GREEN, bold=True, alpha=rev)
    # packet
    p = seg(t, 0.9, 2.0)
    if 0 < p < 1:
        px = 500 + (780 - 500) * p
        rrect(c, px - 60, 330, 120, 46, 10)
        c.set_source_rgb(*ORANGE)
        c.fill()
        text(c, "Enc(250k)", px, 360, 18, BLACK, bold=True, align="center")
    text(c, "The program adds and subtracts ciphertexts — it never sees the amount.", W / 2, 600, 22, GREY, align="center", alpha=seg(t, 1.6, 2.2))
    text(c, "C = ( r·G ,  m·G + r·P_btc )", W / 2, 650, 24, ORANGE, font=MONO, align="center", alpha=seg(t, 2.0, 2.6))


def s_pair(c, t):
    bg_dark(c)
    header(c, "04", "Every token trades against BTC", t)
    x0, y0, w, h = 140, 560, 760, 380
    a = seg(t, 0.1, 0.5)
    c.set_source_rgba(*LINE, a)
    c.set_line_width(2)
    c.move_to(x0, y0 - h)
    c.line_to(x0, y0)
    c.line_to(x0 + w, y0)
    c.stroke()
    text(c, "price (sats)", x0, y0 - h - 14, 16, GREY, alpha=a)
    text(c, "tokens sold →", x0 + w, y0 + 30, 16, GREY, align="right", alpha=a)
    vs0, vt0 = 30e6, 1073e6
    k = vs0 * vt0

    def pt(f):
        vt = vt0 - 800e6 * f
        price = k / vt / vt
        return x0 + w * f, y0 - h * (price / (k / 273e6 / 273e6))

    p = seg(t, 0.3, 2.0)
    c.set_source_rgb(*ORANGE)
    c.set_line_width(5)
    for i in range(int(200 * p) + 1):
        x, y = pt(i / 200 * p if p else 0)
        (c.move_to if i == 0 else c.line_to)(x, y)
    c.stroke()
    x, y = pt(p)
    c.arc(x, y, 10, 0, 2 * math.pi)
    c.fill()
    card(c, 950, 200, 270, 330, a)
    text(c, "OPILL / BTC", 975, 245, 24, WHITE, bold=True, alpha=a)
    sold = 800 * p
    rows = [("sold", f"{sold:,.0f}M"), ("progress", f"{p * 100:,.1f}%"), ("fee", "1.00%"), ("reserve", f"{0.879 * (p ** 1.6):.3f} BTC")]
    for i, (kk, v) in enumerate(rows):
        text(c, kk, 975, 300 + i * 44, 18, GREY, font=MONO, alpha=a)
        text(c, v, 1195, 300 + i * 44, 20, ORANGE if i == 1 else WHITE, font=MONO, align="right", alpha=a)
    text(c, "graduates to an AMM pool at 100%", 1085, 500, 15, GREY, align="center", alpha=seg(t, 1.8, 2.2))


def s_anchor(c, t):
    bg_dark(c)
    header(c, "05", "Every epoch is anchored to Bitcoin", t)
    shift = 230 * seg(t, 1.4, 2.2)
    for i in range(6):
        x = 70 + i * 230 - shift
        a = 1.0
        card(c, x, 210, 190, 170, a, border=ORANGE if i == 4 else LINE)
        text(c, f"#{874_210 + i:,}", x + 20, 250, 22, WHITE, bold=True)
        for r in range(3):
            c.set_source_rgb(*LINE)
            c.rectangle(x + 20, 275 + r * 22, 150 - r * 30, 10)
            c.fill()
        if i < 5:
            c.set_source_rgb(*LINE)
            c.rectangle(x + 190, 292, 40, 4)
            c.fill()
    # payload dropping into block #4
    p = seg(t, 0.4, 1.3)
    bx = 70 + 4 * 230 - shift + 95
    py = 560 - (560 - 340) * p
    rrect(c, bx - 150, py - 26, 300, 52, 10)
    c.set_source_rgba(*ORANGE, 1 - seg(t, 1.2, 1.45))
    c.fill()
    text(c, "OP_RETURN  BTCD·01·epoch 17", bx, py + 7, 18, BLACK, font=MONO, bold=True, align="center", alpha=1 - seg(t, 1.2, 1.45))
    a = seg(t, 1.6, 2.1)
    text(c, "6a29 42544344 01 00000011 fe14a542…70ead97b", W / 2, 470, 22, ORANGE_SOFT, font=MONO, align="center", alpha=a)
    text(c, "Merkle root of every manifest in the epoch, committed in 41 bytes.", W / 2, 520, 22, GREY, align="center", alpha=a)
    check(c, W / 2 - 170, 600, seg(t, 2.1, 2.5))
    text(c, "inclusion proof verified", W / 2 - 140, 608, 24, WHITE, bold=True, alpha=seg(t, 2.1, 2.5))


def s_outro(c, t):
    c.set_source_rgb(*ORANGE)
    c.paint()
    p = seg(t, 0, 0.6)
    wordmark(c, W / 2, H / 2 - 40, 620, alpha=p)
    text(c, "cargo test  ·  pnpm test  ·  anchor build", W / 2, H / 2 + 120, 24, BLACK, font=MONO, bold=True, align="center", alpha=seg(t, 0.4, 1.0))


FILM = [(s_intro, 2.6), (s_sign, 3.2), (s_issue, 3.0), (s_encrypt, 3.4), (s_pair, 2.6), (s_anchor, 2.8), (s_outro, 1.8)]


# ── terminal demo ──────────────────────────────────────────────────────────
def terminal_scene(lines):
    per_line = 0.24

    def draw(c, t):
        c.set_source_rgb(*ORANGE)
        c.paint()
        rrect(c, 40, 30, W - 80, H - 60, 16)
        c.set_source_rgb(0.07, 0.07, 0.07)
        c.fill()
        rrect(c, 40, 30, W - 80, 44, 16)
        c.set_source_rgb(0.12, 0.12, 0.12)
        c.fill()
        for i, col in enumerate([(1, 0.37, 0.34), (1, 0.74, 0.18), (0.16, 0.79, 0.25)]):
            c.set_source_rgb(*col)
            c.arc(72 + i * 24, 52, 7, 0, 2 * math.pi)
            c.fill()
        text(c, "bitcode — cargo run --example walkthrough", W / 2, 58, 16, GREY, font=MONO, align="center")
        prompt = "$ cargo run --release --example walkthrough --all-features"
        n = int(len(prompt) * seg(t, 0.2, 1.2))
        text(c, prompt[:n], 70, 110, 17, ORANGE, font=MONO, bold=True)
        shown = int(max(0, t - 1.4) / per_line)
        visible = lines[:shown]
        y = 140
        start = max(0, len(visible) - 21)
        for ln in visible[start:]:
            col = ORANGE if ln.startswith("──") else (GREEN if "✔" in ln else WHITE)
            text(c, ln[:96], 70, y, 16, col, font=MONO, bold=ln.startswith("──"))
            y += 25
        if int(t * 2) % 2 == 0:
            c.set_source_rgb(*ORANGE)
            c.rectangle(70, y - 16, 10, 20)
            c.fill()

    return draw, 1.4 + per_line * len(lines) + 2.2


# ── encoding ───────────────────────────────────────────────────────────────
def encode(draw, dur, path):
    tmp = path.with_suffix(".part.mp4")
    proc = subprocess.Popen([
        "ffmpeg", "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", f"{W}x{H}",
        "-r", str(FPS), "-i", "-", "-c:v", "libx264", "-preset", "veryfast", "-crf", "20",
        "-pix_fmt", "yuv420p", "-movflags", "+faststart", str(tmp)], stdin=subprocess.PIPE)
    surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, W, H)
    for f in range(int(dur * FPS)):
        c = cairo.Context(surf)
        draw(c, f / FPS)
        surf.flush()
        proc.stdin.write(bytes(surf.get_data()))
    proc.stdin.close()
    if proc.wait() != 0:
        sys.exit(f"ffmpeg failed for {path}")
    os.replace(tmp, path)


def to_gif(mp4, gif, width=720, fps=15):
    vf = f"fps={fps},scale={width}:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=96:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle"
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(mp4), "-vf", vf, str(gif)], check=True)


def still(draw, t, path):
    surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, W, H)
    draw(cairo.Context(surf), t)
    surf.write_to_png(str(path))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    if "--stills" in sys.argv:
        for i, (fn, d) in enumerate(FILM):
            still(fn, d * 0.85, Path(f"/tmp/still_{i}.png"))
        return
    with tempfile.TemporaryDirectory() as td:
        parts = []
        for i, (fn, d) in enumerate(FILM):
            p = Path(td) / f"scene{i}.mp4"
            encode(fn, d, p)
            parts.append(p)
        lst = Path(td) / "list.txt"
        lst.write_text("".join(f"file '{p}'\n" for p in parts))
        film = OUT / "bitcode-how-it-works.mp4"
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", str(lst),
                        "-c", "copy", "-movflags", "+faststart", str(film)], check=True)
        to_gif(film, OUT / "bitcode-how-it-works.gif")

    lines = (Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "assets/media/walkthrough.txt").read_text().splitlines()
    draw, dur = terminal_scene(lines)
    demo = OUT / "bitcode-terminal-demo.mp4"
    encode(draw, dur, demo)
    to_gif(demo, OUT / "bitcode-terminal-demo.gif", width=760, fps=12)
    still(s_intro, 2.5, OUT / "bitcode-poster.png")


if __name__ == "__main__":
    main()
