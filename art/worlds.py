#!/usr/bin/env python3
"""Wallpapers drawn from code.

  worlds.py manga OUT [--size WxH] [--seed N]    focus lines and screentone, black ink on white (Noir)

OUT may end in .png, .jpg or .webp. Needs numpy and Pillow.
"""
import argparse
import math

import numpy as np
from PIL import Image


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
    ap.add_argument("kind", choices=["manga"])
    ap.add_argument("out")
    ap.add_argument("--size", default="1920x1080")
    ap.add_argument("--seed", type=int, default=7)
    a = ap.parse_args()
    w, h = (int(v) for v in a.size.split("x"))
    rng = np.random.default_rng(a.seed)
    img = {"manga": manga}[a.kind](w, h, rng)
    im = Image.fromarray((np.clip(img, 0, 1) * 255 + 0.5).astype(np.uint8), "RGB")
    if a.out.lower().endswith((".jpg", ".jpeg")):
        im.save(a.out, quality=93, subsampling=0, optimize=True)
    elif a.out.lower().endswith(".webp"):
        im.save(a.out, quality=86 if a.kind == "manga" else 92, method=6)
    else:
        im.save(a.out, optimize=True)


if __name__ == "__main__":
    main()
