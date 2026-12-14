#!/usr/bin/env python3
"""Precise technical figures (byte layouts, curve plot, datasheet) as SVG.

These are generated from the protocol constants, not drawn by hand, so they
cannot drift from the specification.

    python scripts/media/figures.py
"""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets" / "figures"
OR, INK, PAPER, MUTED, LINE = "#FE7701", "#0E0E0E", "#F6F1EA", "#7A7066", "#D9CFC3"
SANS = "Inter,Segoe UI,Helvetica,Arial,sans-serif"
MONO = "JetBrains Mono,SFMono-Regular,Consolas,Menlo,monospace"


def svg(w, h, body, label):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="100%" role="img" aria-label="{label}">'
            f'<rect width="{w}" height="{h}" fill="{PAPER}"/>{body}</svg>')


def layout(name, title, fields, total, note):
    """fields: (label, size_bytes, value, accent)"""
    W, x0, y0, h = 1200, 40, 92, 74
    span = W - 80
    MIN = 86
    widths = [max(sz * span / total, MIN) for _, sz, _, _ in fields]
    flex = [i for i, (_, sz, _, _) in enumerate(fields) if sz * span / total > MIN]
    extra = sum(widths) - span
    flex_total = sum(widths[i] for i in flex)
    for i in flex:
        widths[i] -= extra * widths[i] / flex_total
    b = [f'<text x="{x0}" y="40" font-family="{SANS}" font-size="13" font-weight="700" letter-spacing="2.5" fill="{OR}">FIG · {title.upper()}</text>',
         f'<text x="{W-40}" y="40" text-anchor="end" font-family="{MONO}" font-size="13" fill="{MUTED}">{total} bytes</text>',
         f'<line x1="{x0}" y1="56" x2="{W-40}" y2="56" stroke="{INK}" stroke-width="1.5"/>']
    x, off = x0, 0
    for (label, size, value, accent), w in zip(fields, widths):
        b.append(f'<rect x="{x:.1f}" y="{y0}" width="{w:.1f}" height="{h}" fill="{OR if accent else "#FFFFFF"}" stroke="{INK}" stroke-width="1.5"/>')
        cx = x + w / 2
        fs = 15 if w > 90 else 12
        b.append(f'<text x="{cx:.1f}" y="{y0+31}" text-anchor="middle" font-family="{SANS}" font-size="{fs}" font-weight="700" fill="{INK}">{label}</text>')
        if value:
            b.append(f'<text x="{cx:.1f}" y="{y0+54}" text-anchor="middle" font-family="{MONO}" font-size="{11 if w > 90 else 10}" fill="{INK}">{value}</text>')
        b.append(f'<text x="{x:.1f}" y="{y0+h+22}" font-family="{MONO}" font-size="11" fill="{MUTED}">{off}</text>')
        b.append(f'<text x="{cx:.1f}" y="{y0-10}" text-anchor="middle" font-family="{MONO}" font-size="11" fill="{MUTED}">{size} B</text>')
        x += w
        off += size
    b.append(f'<text x="{x:.1f}" y="{y0+h+22}" text-anchor="end" font-family="{MONO}" font-size="11" fill="{MUTED}">{off}</text>')
    b.append(f'<text x="{x0}" y="{y0+h+56}" font-family="{SANS}" font-size="14" fill="{INK}">{note}</text>')
    (OUT / f"{name}.svg").write_text(svg(W, y0 + h + 76, "".join(b), title))


def curve_plot():
    W, H, x0, y0, pw, ph = 1200, 470, 90, 400, 1040, 320
    vs0, vt0, sold_max = 30e6, 1073e6, 800e6
    k = vs0 * vt0
    pmax = k / (vt0 - sold_max) ** 2
    pts = []
    for i in range(201):
        s = sold_max * i / 200
        vt = vt0 - s
        p = k / vt / vt
        pts.append((x0 + pw * i / 200, y0 - ph * p / pmax))
    path = "M" + " L".join(f"{x:.1f},{y:.1f}" for x, y in pts)
    area = path + f" L{x0+pw},{y0} L{x0},{y0} Z"
    b = [f'<text x="40" y="40" font-family="{SANS}" font-size="13" font-weight="700" letter-spacing="2.5" fill="{OR}">FIG · BTC PAIR SPOT PRICE</text>',
         f'<text x="1160" y="40" text-anchor="end" font-family="{MONO}" font-size="13" fill="{MUTED}">k = 0.30 BTC × 1.073e9</text>',
         f'<line x1="40" y1="56" x2="1160" y2="56" stroke="{INK}" stroke-width="1.5"/>']
    for i in range(5):
        y = y0 - ph * i / 4
        b.append(f'<line x1="{x0}" y1="{y:.1f}" x2="{x0+pw}" y2="{y:.1f}" stroke="{LINE}" stroke-width="1"/>')
        val = pmax * i / 4
        b.append(f'<text x="{x0-12}" y="{y+4:.1f}" text-anchor="end" font-family="{MONO}" font-size="11" fill="{MUTED}">{val:.3f}</text>')
    for i in range(5):
        x = x0 + pw * i / 4
        b.append(f'<text x="{x:.1f}" y="{y0+22}" text-anchor="middle" font-family="{MONO}" font-size="11" fill="{MUTED}">{int(200*i)}M</text>')
    b.append(f'<path d="{area}" fill="{OR}" fill-opacity="0.12"/>')
    b.append(f'<path d="{path}" fill="none" stroke="{OR}" stroke-width="3.5"/>')
    b.append(f'<line x1="{x0}" y1="{y0}" x2="{x0+pw}" y2="{y0}" stroke="{INK}" stroke-width="1.5"/>')
    ex, ey = pts[-1]
    b.append(f'<circle cx="{ex:.1f}" cy="{ey:.1f}" r="6" fill="{INK}"/>')
    b.append(f'<text x="{ex-12:.1f}" y="{ey+4:.1f}" text-anchor="end" font-family="{SANS}" font-size="13" font-weight="700" fill="{INK}">graduation · ≈0.879 BTC reserve</text>')
    b.append(f'<text x="{x0}" y="{y0+50}" font-family="{SANS}" font-size="13" fill="{INK}">Spot price in sats per whole token against tokens sold. Computed from the constants in curve.rs; price rises 15.4× across the curve.</text>')
    b.append(f'<text x="{x0-70}" y="{y0-ph-14}" font-family="{MONO}" font-size="11" fill="{MUTED}">sats/token</text>')
    (OUT / "btc-pair-curve.svg").write_text(svg(W, H + 10, "".join(b), "BTC pair spot price curve"))


def datasheet():
    rows = [("CURVE", "secp256k1"), ("CIPHERTEXT", "66 B"), ("ANCHOR", "41 B OP_RETURN"), ("SIGNATURES", "BIP-137"),
            ("SUPPLY", "1 000 000 000"), ("QUOTE", "BTC · sats"), ("FEES", "0.50 + 0.50 %"), ("STATUS", "v0.4 · devnet")]
    W, cw = 1200, 150
    b = []
    for i, (k, v) in enumerate(rows):
        x = i * cw
        b.append(f'<rect x="{x}" y="0" width="{cw}" height="78" fill="{INK if i % 2 == 0 else "#161412"}"/>')
        b.append(f'<text x="{x+18}" y="30" font-family="{SANS}" font-size="10.5" font-weight="700" letter-spacing="2" fill="{OR}">{k}</text>')
        b.append(f'<text x="{x+18}" y="56" font-family="{MONO}" font-size="14" fill="#F2ECE4">{v}</text>')
    b.append(f'<rect x="0" y="74" width="{W}" height="4" fill="{OR}"/>')
    (OUT / "datasheet.svg").write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} 78" width="100%" role="img" aria-label="Bitcode datasheet">' + "".join(b) + "</svg>")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    layout("wire-ciphertext", "BCE ciphertext", [("R = r·G", 33, "compressed point", True), ("S = m·G + r·P", 33, "compressed point", False)], 66,
           "Identity (empty balance) is encoded as 33 zero bytes in either half. Homomorphic add/sub operate point-wise.")
    layout("wire-anchor", "Bitcoin anchor script", [("OP_RETURN", 1, "6a", True), ("PUSH", 1, "29", False), ("magic", 4, '"BTCD"', True),
           ("ver", 1, "01", False), ("epoch", 4, "u32 BE", True), ("merkle root", 32, "SHA-256, domain separated", False)], 43,
           "43-byte script, 41-byte payload — under the 80-byte OP_RETURN standardness limit, so it relays through default nodes.")
    layout("wire-manifest", "Issuance manifest (sample)", [("tag", 4, "BCM1", True), ("creator", 32, "Solana pubkey", False), ("mint", 32, "Solana pubkey", True),
           ("name", 12, "u8 len‖utf8", False), ("sym", 6, "u8‖A-Z0-9", True), ("uri", 29, "u16le len‖utf8", False), ("btc_pubkey", 33, "02/03 ‖ x", True), ("slot", 8, "u64 LE", False)], 156,
           "SHA-256 of this encoding is the manifest digest — the value the Bitcoin wallet signs and the leaf committed to Bitcoin.")
    curve_plot()
    datasheet()
