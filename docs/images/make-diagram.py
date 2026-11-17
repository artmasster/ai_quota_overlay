#!/usr/bin/env python3
"""Writes the "where your sign-in goes" diagram once per README language.

Run from the repository root:  python docs/images/make-diagram.py
Add a language by adding one entry to TEXT and linking the new file from its README.
"""
from pathlib import Path
from xml.sax.saxutils import escape

OUT = Path(__file__).parent

TEXT = {
    "": {
        "label": "You sign in once in the browser; Ai Quota Overlay keeps the tokens on this computer and asks each "
                 "provider's own servers directly, with no server in between",
        "pc": "This computer",
        "signin": ("Sign in once", "in your browser"),
        "app": ("Ai Quota Overlay", "tokens stay here"),
        "link": ("asks directly", "every 1 to 5 min"),
        "none": "no server in between",
        "servers": "Each provider's own servers",
    },
    ".th": {
        "label": "login ครั้งเดียวในเบราว์เซอร์ Ai Quota Overlay เก็บ token ไว้ในเครื่องนี้ "
                 "แล้วถามเซิร์ฟเวอร์ของแต่ละเจ้าโดยตรง ไม่มีเซิร์ฟเวอร์กลาง",
        "pc": "เครื่องของคุณ",
        "signin": ("login ครั้งเดียว", "ในเบราว์เซอร์"),
        "app": ("Ai Quota Overlay", "token อยู่ในเครื่องนี้"),
        "link": ("ถามตรง", "ทุก 1 ถึง 5 นาที"),
        "none": "ไม่มีเซิร์ฟเวอร์กลาง",
        "servers": "เซิร์ฟเวอร์ของแต่ละเจ้าเอง",
    },
}

FONT = "system-ui, -apple-system, 'Segoe UI', Roboto, 'Noto Sans', 'Noto Sans Thai', 'Leelawadee UI', sans-serif"
BG, CARD, LINE = "#17181c", "#23252b", "#3a3d45"
MAIN, DIM = "#f4f4f5", "#a1a4ad"
CORAL, GREEN, LAVENDER, BLUE, TRACK = "#d97757", "#10a37f", "#a5b4fc", "#58a6ff", "#3b3d44"

W, H = 980, 290
BW, BH = 176, 120


def ring(cx, cy, r, color, part, width=5):
    """A quota ring: a full grey track and a coloured arc covering `part` of it, starting at the top."""
    import math
    a = 2 * math.pi * part
    ex, ey = cx + r * math.sin(a), cy - r * math.cos(a)
    large = 1 if part > 0.5 else 0
    return (
        f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="none" stroke="{TRACK}" stroke-width="{width}"/>'
        f'<path d="M{cx} {cy - r} A{r} {r} 0 {large} 1 {ex:.1f} {ey:.1f}" fill="none" stroke="{color}" '
        f'stroke-width="{width}" stroke-linecap="round"/>'
    )


def box(x, y, title, note, icon, accent=LINE):
    cx = x + BW / 2
    return (
        f'<rect x="{x}" y="{y}" width="{BW}" height="{BH}" rx="14" fill="{CARD}" stroke="{accent}" stroke-width="1.5"/>'
        f'<g transform="translate({cx} {y + 36})">{icon}</g>'
        f'<text x="{cx}" y="{y + 82}" font-size="16" font-weight="700" fill="{MAIN}" text-anchor="middle">{escape(title)}</text>'
        f'<text x="{cx}" y="{y + 103}" font-size="13" fill="{DIM}" text-anchor="middle">{escape(note)}</text>'
    )


def chip(x, y, name, color, part):
    return (
        f'<rect x="{x}" y="{y}" width="132" height="52" rx="12" fill="{CARD}" stroke="{LINE}" stroke-width="1.5"/>'
        + ring(x + 28, y + 26, 11, color, part, 4.5)
        + f'<text x="{x + 50}" y="{y + 31}" font-size="15" font-weight="700" fill="{color}">{escape(name)}</text>'
    )


ICON_KEY = (
    f'<circle cx="-12" cy="0" r="9" fill="none" stroke="{CORAL}" stroke-width="4.5"/>'
    f'<path d="M-3 0 H20 M12 0 v8 M19 0 v6" fill="none" stroke="{CORAL}" stroke-width="4.5" stroke-linecap="round"/>'
)
ICON_RINGS = ring(0, 0, 17, CORAL, 0.68) + ring(0, 0, 8, GREEN, 0.4, 4.5)


def diagram(t):
    gx, gy, gw, gh = 22, 40, 442, 228   # this computer
    sx, sw = 648, 310                    # the providers
    by = gy + 76
    ax, bx = gx + 24, gx + gw - 24 - BW
    my = by + BH / 2
    lx0, lx1 = gx + gw + 14, sx - 14
    lmid = (lx0 + lx1) / 2
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}" font-family="{FONT}" '
        f'role="img" aria-label="{escape(t["label"])}">',
        f'<rect width="{W}" height="{H}" rx="18" fill="{BG}"/>',
        f'<rect x="{gx}" y="{gy}" width="{gw}" height="{gh}" rx="14" fill="none" stroke="{LINE}" stroke-width="2" stroke-dasharray="7 7"/>',
        f'<text x="{gx + 20}" y="{gy + 32}" font-size="15" fill="{DIM}">{escape(t["pc"])}</text>',
        f'<rect x="{sx}" y="{gy}" width="{sw}" height="{gh}" rx="14" fill="none" stroke="{LINE}" stroke-width="2" stroke-dasharray="7 7"/>',
        f'<text x="{sx + 20}" y="{gy + 32}" font-size="15" fill="{DIM}">{escape(t["servers"])}</text>',
        # sign in -> app
        f'<g fill="none" stroke="{DIM}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round">'
        f'<path d="M{ax + BW + 8} {my} H{bx - 10}"/><path d="M{bx - 16} {my - 7} l8 7 l-8 7"/></g>',
        # app <-> providers
        f'<g fill="none" stroke="{GREEN}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round">'
        f'<path d="M{lx0} {my} H{lx1}"/><path d="M{lx0 + 8} {my - 7} l-8 7 l8 7"/><path d="M{lx1 - 8} {my - 7} l8 7 l-8 7"/></g>',
        f'<text x="{lmid}" y="{my - 34}" font-size="14" font-weight="700" fill="{MAIN}" text-anchor="middle">{escape(t["link"][0])}</text>',
        f'<text x="{lmid}" y="{my - 15}" font-size="13" fill="{DIM}" text-anchor="middle">{escape(t["link"][1])}</text>',
        f'<text x="{lmid}" y="{my + 28}" font-size="13" fill="{GREEN}" text-anchor="middle">{escape(t["none"])}</text>',
        box(ax, by, *t["signin"], ICON_KEY),
        box(bx, by, *t["app"], ICON_RINGS, CORAL),
        chip(sx + 16, by, "Claude", CORAL, 0.62),
        chip(sx + 162, by, "Codex", GREEN, 0.29),
        chip(sx + 16, by + 68, "Cursor", LAVENDER, 0.14),
        chip(sx + 162, by + 68, "Copilot", BLUE, 0.63),
        "</svg>",
    ]
    return "\n".join(parts) + "\n"


for suffix, text in TEXT.items():
    path = OUT / f"how-it-works{suffix}.svg"
    path.write_text(diagram(text), encoding="utf-8", newline="\n")
    print("wrote", path)
