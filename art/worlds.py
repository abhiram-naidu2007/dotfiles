#!/usr/bin/env python3
"""Wallpapers for the worlds that have no pictures of their own, drawn from code.

  worlds.py fluent OUT [--size WxH] [--seed N]   a bloom of glass petals over Mica (Fluent)
  worlds.py verse OUT [--size WxH] [--seed N]    a night city in offset print: halftone sky,
                                                 ink skyline, magenta and cyan misregistration,
                                                 action lines and glitch bands (Spider-Verse)
  worlds.py manga OUT [--size WxH] [--seed N]    focus lines and screentone, black ink on white (Sumi)

OUT may end in .png, .jpg or .webp. Needs numpy and Pillow.
"""
import argparse
import math

import numpy as np
from PIL import Image, ImageFilter


def hexrgb(h):
    h = h.lstrip("#")
    return np.array([int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)], dtype=np.float32)


def smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0, 1)
    return t * t * (3 - 2 * t)


def over(img, color, alpha):
    """Paint `color` (rgb or HxWx3) over img with per-pixel alpha (HxW)."""
    a = alpha[..., None]
    img *= 1 - a
    img += a * color


def grid(w, h):
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    return x, y


def halftone(x, y, cell, angle, amount):
    """Coverage of round dots on a rotated grid; `amount` (0..1, per pixel) sets dot area."""
    c, s = math.cos(angle), math.sin(angle)
    u = (x * c - y * s) / cell
    v = (x * s + y * c) / cell
    du, dv = u - np.floor(u) - 0.5, v - np.floor(v) - 0.5
    d = np.sqrt(du * du + dv * dv)
    r = np.sqrt(np.clip(amount, 0, 1) / math.pi)   # dot area = amount of the cell
    aa = 0.75 / cell
    return smooth(r + aa, r - aa, d)


def fluent(w, h, rng):
    x, y = grid(w, h)
    img = np.zeros((h, w, 3), np.float32)
    top, bottom = hexrgb("#0a1020"), hexrgb("#121c36")
    img[:] = top + (bottom - top) * (y / h)[..., None]
    cx, cy = w * 0.60, h * 0.56
    glow = np.exp(-(((x - cx) / (w * 0.42)) ** 2 + ((y - cy) / (h * 0.42)) ** 2))
    over(img, hexrgb("#1f4fb4"), glow * 0.55)
    petals = Image.new("RGBA", (w, h))
    pal = [hexrgb(c) for c in ("#7fd6ff", "#3d8bff", "#2a4fd6", "#9a7bff", "#c7a6ff")]
    n = 7
    for i in range(n):
        ang = -0.55 + i * (2 * math.pi / n) * 0.42 + rng.uniform(-0.06, 0.06)
        L, Wd = h * rng.uniform(0.40, 0.50), h * rng.uniform(0.12, 0.16)
        c, s = math.cos(ang), math.sin(ang)
        dx, dy = x - cx, y - cy
        u = dx * c + dy * s                 # along the petal, from the centre out
        v = -dx * s + dy * c                # across it
        t = u / L
        half = Wd * np.clip(np.sin(np.clip(t, 0, 1) * math.pi), 0, 1) ** 0.8   # leaf outline: thin at both ends
        inside = smooth(1.5, -1.5, np.abs(v) - half) * (t > 0) * (t < 1)
        col_a, col_b = pal[i % len(pal)], pal[(i + 2) % len(pal)]
        tt = np.clip(t, 0, 1)[..., None]
        col = col_a * (1 - tt) + col_b * tt
        fold = 0.72 + 0.28 * np.clip(v / np.maximum(half, 1), -1, 1)[..., None]   # the crease down the middle
        rim = smooth(4.0, 0.0, half - np.abs(v)) * inside
        rgb = np.clip(col * fold + rim[..., None] * 0.35, 0, 1)
        a = inside * 0.78
        layer = np.dstack([rgb, a[..., None]])
        petals.alpha_composite(Image.fromarray((layer * 255).astype(np.uint8), "RGBA"))
    base = Image.fromarray((np.clip(img, 0, 1) * 255).astype(np.uint8), "RGB").convert("RGBA")
    bloom = petals.filter(ImageFilter.GaussianBlur(h * 0.05))
    base.alpha_composite(bloom)
    base.alpha_composite(petals)
    out = np.asarray(base.convert("RGB")).astype(np.float32) / 255
    out += (rng.random((h, w, 1)).astype(np.float32) - 0.5) / 255 * 1.5   # no banding
    return out


def verse(w, h, rng):
    x, y = grid(w, h)
    ink, paper = hexrgb("#0b0618"), hexrgb("#fff3d6")
    mag, cyan, yel = hexrgb("#ff2e88"), hexrgb("#2de2e6"), hexrgb("#ffe14d")
    sky_top, sky_low = hexrgb("#160a2e"), hexrgb("#5a0f45")
    img = np.zeros((h, w, 3), np.float32)
    img[:] = sky_top + (sky_low - sky_top) * smooth(0.0, 0.8, y / h)[..., None]
    # Ben-Day sky: magenta dots grow towards the horizon
    over(img, mag, halftone(x, y, 14, 0.26, smooth(0.15, 0.85, y / h) * 0.55) * 0.55)
    # the moon in yellow halftone, shaded towards its lower left
    mx, my, mr = w * 0.70, h * 0.30, h * 0.17
    d = np.sqrt((x - mx) ** 2 + (y - my) ** 2)
    disc = smooth(mr + 1.5, mr - 1.5, d)
    shade = np.clip(0.95 - 0.55 * ((mx - x) / mr + (y - my) / mr + 1) / 2, 0.25, 0.95)
    over(img, yel, disc * 0.25)
    over(img, yel, disc * halftone(x, y, 9, 0.78, shade))
    over(img, ink, smooth(3.2, 1.2, np.abs(d - mr)))
    # action lines out of the moon
    ang = np.arctan2(y - my, x - mx)
    rays = (np.sin(ang * 48 + 1.3) > 0.985) * smooth(mr * 1.15, mr * 1.6, d) * smooth(h * 1.1, h * 0.5, d)
    over(img, paper, rays * 0.35)
    # skyline: buildings with lit windows, printed three times off register
    sky = np.zeros((h, w), np.float32)
    lit = np.zeros((h, w), np.float32)
    xpos = 0
    while xpos < w:
        bw = int(rng.uniform(0.04, 0.11) * w)
        top = int(h * rng.uniform(0.42, 0.78))
        sky[top:, xpos:xpos + bw] = 1
        if rng.random() < 0.35:   # a spire
            sw = max(4, bw // 8)
            sx = xpos + bw // 2 - sw // 2
            sky[top - int(h * rng.uniform(0.05, 0.12)):top, sx:sx + sw] = 1
        for wy in range(top + 14, h - 10, 22):
            for wx in range(xpos + 10, xpos + bw - 14, 18):
                if rng.random() < 0.28:
                    lit[wy:wy + 9, wx:wx + 7] = 1
        xpos += bw + int(rng.uniform(0, 0.012) * w)
    def shift(a, dx, dy):
        out = np.zeros_like(a)
        ys, yd = (slice(0, h - dy), slice(dy, h)) if dy >= 0 else (slice(-dy, h), slice(0, h + dy))
        xs, xd = (slice(0, w - dx), slice(dx, w)) if dx >= 0 else (slice(-dx, w), slice(0, w + dx))
        out[yd, xd] = a[ys, xs]
        return out
    over(img, cyan, shift(sky, 9, 5) * 0.9)
    over(img, mag, shift(sky, -7, -3) * 0.85)
    over(img, ink, sky)
    face = sky * halftone(x, y, 7, 0.78, 0.18 + 0.25 * smooth(0.5, 1.0, y / h))
    over(img, hexrgb("#3a1a6e"), face * 0.8)
    over(img, yel, lit * 0.95)
    over(img, cyan, shift(lit, 3, 2) * (1 - lit) * 0.6)
    # glitch bands: a strip slides sideways and splits into its colours
    for _ in range(3):
        y0 = int(rng.uniform(0.08, 0.92) * h)
        bh = int(rng.uniform(6, 16))
        dx = int(rng.uniform(-28, 28))
        band = img[y0:y0 + bh].copy()
        img[y0:y0 + bh, :, 0] = np.roll(band[..., 0], dx + 6, axis=1)
        img[y0:y0 + bh, :, 1] = np.roll(band[..., 1], dx, axis=1)
        img[y0:y0 + bh, :, 2] = np.roll(band[..., 2], dx - 6, axis=1)
    return np.clip(img, 0, 1)


def manga(w, h, rng):
    x, y = grid(w, h)
    img = np.ones((h, w, 3), np.float32) * hexrgb("#f4f1ea")
    cx, cy = w * 0.5, h * 0.52
    ang = np.arctan2(y - cy, x - cx)
    d = np.sqrt((x - cx) ** 2 + (y - cy) ** 2)
    # screentone: a dot gradient darkening towards the edges
    tone = halftone(x, y, 8, 0.785, smooth(h * 0.25, h * 1.0, d) * 0.55)
    over(img, np.zeros(3, np.float32), tone)
    # focus lines (shuuchuu-sen): uneven black wedges converging on the centre
    k = 220
    seeds = rng.random(k)
    idx = ((ang + math.pi) / (2 * math.pi) * k).astype(int) % k
    frac = ((ang + math.pi) / (2 * math.pi) * k) % 1
    width = 0.08 + 0.42 * seeds[idx]
    start = h * (0.22 + 0.25 * seeds[(idx * 7) % k])
    line = smooth(width, width * 0.6, np.abs(frac - 0.5) * 2) * smooth(start, start + h * 0.18, d)
    over(img, np.zeros(3, np.float32), line * 0.92)
    # a seal-red stamp, bottom right
    sx, sy, ss = w * 0.90, h * 0.84, h * 0.055
    box = (np.abs(x - sx) < ss) & (np.abs(y - sy) < ss)
    edge = box & ((np.abs(x - sx) > ss - 5) | (np.abs(y - sy) > ss - 5))
    over(img, hexrgb("#c8102e"), (box * 0.85 * (0.75 + 0.25 * rng.random((h, w))) + edge * 0.15).astype(np.float32))
    return img


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("kind", choices=["fluent", "verse", "manga"])
    ap.add_argument("out")
    ap.add_argument("--size", default="1920x1080")
    ap.add_argument("--seed", type=int, default=7)
    a = ap.parse_args()
    w, h = (int(v) for v in a.size.split("x"))
    rng = np.random.default_rng(a.seed)
    img = {"fluent": fluent, "verse": verse, "manga": manga}[a.kind](w, h, rng)
    im = Image.fromarray((np.clip(img, 0, 1) * 255 + 0.5).astype(np.uint8), "RGB")
    if a.out.lower().endswith((".jpg", ".jpeg")):
        im.save(a.out, quality=93, subsampling=0, optimize=True)
    elif a.out.lower().endswith(".webp"):
        im.save(a.out, quality=86 if a.kind == "manga" else 92, method=6)
    else:
        im.save(a.out, optimize=True)


if __name__ == "__main__":
    main()
