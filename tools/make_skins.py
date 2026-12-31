"""Draws the pictures of the ball skins: assets/skins/<skin>/<number>.png. Everything is drawn by
this program, without pictures made by others.

Usage: python3 tools/make_skins.py (needs numpy and pillow). Takes about a minute.
The numbers on the balls are not part of the pictures, the game adds them.
"""

import math
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

OUT = Path(__file__).resolve().parent.parent / "assets/skins"
S = 768  # drawn at this size, saved smaller
# Colors of the balls without a skin, the same as in src/draw/style.rs
BALLS = "f26b6b f5b84d 7bcf56 3dc4bf 529cf5 a676f0 f37cc4 f5914f cfd957 3fd48c".split()


def rgb(h):
    return np.array([int(h[i : i + 2], 16) for i in (0, 2, 4)], float)


def tup(h, a=255):
    return tuple(int(v) for v in rgb(h)) + (a,)


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return a + (b - a) * t[..., None]


# Every pixel as a point in a circle of radius 1 (X, Y), and its height on a ball (Z).
# Patterns made from all three look as if they were painted on a ball.
Y, X = np.mgrid[0:S, 0:S]
X = (X + 0.5) / S * 2 - 1
Y = (Y + 0.5) / S * 2 - 1
D = np.hypot(X, Y)
Z = np.sqrt(np.clip(1 - D * D, 0, 1))


def noise(P, seed, octaves=5):
    """Cloudy random pattern in three dimensions, about 0 to 1."""
    rng = np.random.default_rng(seed)
    g = rng.random((32, 32, 32))
    tot = 0
    amp = 0.5
    norm = 0
    for o in range(octaves):
        q = [p * 2**o + 7.3 * (o + 1) for p in P]
        i = [np.floor(v).astype(int) for v in q]
        f = [v - k for v, k in zip(q, i)]
        f = [v * v * (3 - 2 * v) for v in f]
        s = 0
        for c in range(8):
            b = [(c >> k) & 1 for k in range(3)]
            w = 1
            for k in range(3):
                w = w * (f[k] if b[k] else 1 - f[k])
            s = s + w * g[(i[0] + b[0]) % 32, (i[1] + b[1]) % 32, (i[2] + b[2]) % 32]
        tot = tot + amp * s
        norm += amp
        amp *= 0.5
    return tot / norm


def n3(freq, seed, o=5, sx=1, sy=1):
    return noise((X * freq * sx, Y * freq * sy, Z * freq * sx), seed, o)


def flat(h):
    return np.ones((S, S, 1)) * rgb(h)


def shade(c, dark=0.5, gloss=0.35):
    """Light from the top left, darker at the bottom right, and a shiny spot."""
    l = np.clip(-0.45 * X - 0.55 * Y + 0.72 * Z, 0, 1)
    c = c * (dark + (1.08 - dark) * smooth(0, 0.95, l))[..., None]
    g = np.exp(-(((X + 0.42) / 0.26) ** 2 + ((Y + 0.52) / 0.17) ** 2) * 1.3) * gloss
    return mix(c, rgb("ffffff"), g)


def to_img(c):
    return Image.fromarray(np.clip(c, 0, 255).astype("uint8")).convert("RGBA")


def spots(n, seed, lo, hi, reach=0.9):
    r = np.random.default_rng(seed)
    out = []
    while len(out) < n:
        x, y = r.uniform(-reach, reach, 2)
        s = r.uniform(lo, hi)
        if math.hypot(x, y) < reach and all(math.hypot(x - a, y - b) > (s + t) * 0.95 for a, b, t in out):
            out.append((x, y, s))
    return out


def craters(c, n, seed, lo, hi, dark, light):
    for x, y, s in spots(n, seed, lo, hi):
        f = max(0.35, math.sqrt(max(0, 1 - x * x - y * y)))  # craters near the edge look flatter
        a = math.atan2(y, x)
        u = ((X - x) * math.cos(a) + (Y - y) * math.sin(a)) / f
        v = -(X - x) * math.sin(a) + (Y - y) * math.cos(a)
        d = np.hypot(u, v) / s
        c = mix(c, rgb(light), 0.55 * smooth(1.22, 1.08, d) * smooth(0.9, 1.0, d))
        c = mix(c, rgb(dark), 0.6 * smooth(1.02, 0.92, d))
    return c


# ---- Planets, from small to big as in reality; the smallest is a dwarf planet, the biggest the sun ----
def bands(stops, wob, tilt=0.0):
    y = Y * math.cos(tilt) + X * math.sin(tilt) + wob
    c = flat(stops[0][1])
    for p, h, w in stops[1:]:
        c = mix(c, rgb(h), smooth(p - w, p + w, y))
    return c


def planet(i):
    """Ceres, Pluto, Moon, Mercury, Mars, Venus, Earth, Neptune, Uranus, Saturn, Jupiter, Sun."""
    if i == 0:
        c = mix(flat("56657f"), rgb("7f90ad"), n3(3, 1))
        c = craters(c, 11, 4, 0.07, 0.17, "3f4c64", "a3b2cc")
        return shade(mix(c, rgb("ffffff"), smooth(0.17, 0.06, np.hypot(X - 0.5, Y + 0.42))))
    if i == 1:
        c = mix(flat("a8693f"), rgb("e9bd8c"), smooth(0.35, 0.62, n3(2.6, 5)))
        u, v = (X - 0.05) / 0.62, -(Y - 0.22) / 0.62  # the famous heart on Pluto
        h = (u * u + v * v - 0.55) ** 3 - 1.1 * u * u * v**3
        return shade(mix(c, rgb("fff3dc"), smooth(0.02, -0.02, h)))
    if i == 2:
        c = mix(flat("f3efdf"), rgb("a9a89f"), smooth(0.5, 0.6, n3(1.7, 12, 4)) * 0.85)
        return shade(craters(c, 9, 8, 0.05, 0.13, "b3b0a4", "ffffff"))
    if i == 3:
        c = mix(flat("6f5a5e"), rgb("a88a86"), n3(3.2, 9))
        return shade(craters(c, 20, 3, 0.06, 0.17, "57444a", "d0b2aa"))
    if i == 4:
        c = mix(flat("ee7340"), rgb("a93c1f"), smooth(0.47, 0.6, n3(2.2, 21)))
        cap = np.maximum(smooth(-0.74, -0.82, Y + 0.12 * n3(5, 2)), smooth(0.9, 0.95, Y + 0.1 * n3(5, 3)))
        return shade(mix(c, rgb("fff4ea"), cap))
    if i == 5:
        w = n3(2.2, 31, 4, 1, 2.2)
        s = np.sin((Y + 0.35 * X * X + 1.1 * w) * 11) * 0.5 + 0.5
        return shade(mix(flat("f6d671"), rgb("d79a34"), s * 0.7))
    if i == 6:
        c = mix(flat("1f6fd6"), rgb("3f9df0"), n3(3, 40))
        land = n3(1.75, 57)
        c = mix(c, rgb("4fb84c"), smooth(0.55, 0.565, land))
        c = mix(c, rgb("c9b25f"), smooth(0.62, 0.7, land))
        c = mix(
            c,
            rgb("ffffff"),
            np.maximum(smooth(-0.8, -0.86, Y + 0.1 * n3(5, 2)), smooth(0.86, 0.92, Y + 0.1 * n3(5, 3))),
        )
        return shade(mix(c, rgb("ffffff"), 0.85 * smooth(0.57, 0.66, n3(2.6, 77, 5, 1, 2.2))))
    if i == 7:
        c = bands(
            [
                (-1, "2743c4", 0),
                (-0.45, "3f66ee", 0.2),
                (0.1, "3051d8", 0.15),
                (0.5, "4a78f5", 0.15),
                (0.8, "2743c4", 0.1),
            ],
            0.12 * n3(2, 6),
            0.25,
        )
        e = np.hypot((X + 0.42) / 0.27, (Y - 0.47) / 0.14)
        c = mix(c, rgb("152a86"), smooth(1.05, 0.85, e))
        st = np.abs(Y + 0.45 - 0.18 * X + 0.05 * np.sin(X * 6))
        return shade(
            mix(c, rgb("ffffff"), 0.8 * smooth(0.035, 0.01, st) * smooth(0.62, 0.3, np.abs(X - 0.1)))
        )
    if i == 8:
        c = bands([(-1, "c8fbf6", 0), (-0.3, "93e8e6", 0.35), (0.4, "6fd0d6", 0.35)], 0, 1.2)
        c = shade(c)
        e = np.abs(np.hypot((X + 0.1 * Y) / 0.3, Y / 1.12) - 0.82)  # thin upright ring
        return mix(c, rgb("f4ffff"), 0.75 * smooth(0.035, 0.015, e))
    if i == 9:
        c = shade(
            bands(
                [
                    (-1, "c99d5c", 0),
                    (-0.6, "e9c988", 0.08),
                    (-0.35, "d6ac6a", 0.06),
                    (-0.1, "f3dca4", 0.08),
                    (0.25, "d9b170", 0.06),
                    (0.5, "ecd097", 0.08),
                    (0.75, "bd9152", 0.08),
                ],
                0.04 * n3(2, 6),
                0.3,
            )
        )
        u = X * math.cos(0.3) - Y * math.sin(0.3)
        v = X * math.sin(0.3) + Y * math.cos(0.3)
        e = np.hypot(u / 1.12, v / 0.4)
        front = v > 0  # only the front half of the rings
        ring = smooth(0.72, 0.74, e) * smooth(1.0, 0.98, e) * front
        gap = smooth(0.02, 0.01, np.abs(e - 0.88))
        c = mix(c, c * 0 + rgb("6d4a24"), 0.5 * smooth(0.66, 0.7, e) * smooth(0.74, 0.72, e) * front)
        return mix(c, rgb("fff0c9") * (0.8 + 0.2 * np.sin(e * 90))[..., None], ring * (1 - 0.8 * gap))
    if i == 10:
        wob = 0.1 * (n3(3, 90, 4, 1, 2) - 0.5) + 0.012 * np.sin(X * 22)
        c = bands(
            [
                (-1, "a98565", 0),
                (-0.72, "e8d3b4", 0.04),
                (-0.5, "b8683c", 0.03),
                (-0.27, "f5e6cd", 0.03),
                (-0.02, "e3bd8e", 0.04),
                (0.14, "a9552f", 0.03),
                (0.36, "f3e0c3", 0.03),
                (0.6, "c58a5c", 0.04),
                (0.8, "8f6f58", 0.05),
            ],
            wob,
        )
        e = np.hypot((X - 0.42) / 0.29, (Y - 0.5) / 0.165)
        c = mix(c, rgb("fbeedb"), smooth(1.3, 1.1, e))
        return shade(mix(c, rgb("d2452b") * (1 - 0.15 * np.sin(e * 16))[..., None], smooth(1.02, 0.92, e)))
    w = n3(4.5, 66)
    c = mix(flat("ffd02e"), rgb("ff8a14"), smooth(0.42, 0.62, w))
    c = mix(c, rgb("fff6b0"), smooth(0.6, 0.72, n3(4, 13)))
    c = mix(c, rgb("ff5a0a"), smooth(0.72, 1, D) * 0.85)
    return mix(c, rgb("fffbe0"), 0.5 * smooth(0.6, 0, D))


# ---- Fruit ----
def px(x, y):
    return ((x + 1) / 2 * S, (y + 1) / 2 * S)


def leaf(im, x, y, ang, L, W, col="58b441"):
    d = ImageDraw.Draw(im)
    pts = []
    for s in (1, -1):
        for t in np.linspace(0, 1, 20)[::s]:
            u, v = t * L, s * W * math.sin(math.pi * t**0.8)
            pts.append(
                px(x + u * math.cos(ang) - v * math.sin(ang), y + u * math.sin(ang) + v * math.cos(ang))
            )
    d.polygon(pts, fill=tup(col))
    d.line(
        [px(x, y), px(x + L * 0.85 * math.cos(ang), y + L * 0.85 * math.sin(ang))],
        fill=(255, 255, 255, 110),
        width=5,
    )


def stem(im, pts, w=22, col="7a5230"):
    ImageDraw.Draw(im).line([px(*p) for p in pts], fill=tup(col), width=w, joint="curve")


def slice_(rind, pith, flesh, light, n, rot=0.2):
    """A cut lemon or orange: peel, white edge and segments."""
    c = mix(flat(pith), rgb(rind), smooth(0.875, 0.89, D))
    a = (np.arctan2(Y, X) + rot) % (2 * math.pi / n) - math.pi / n
    gap = np.minimum(np.abs(np.sin(a + math.pi / n)), np.abs(np.sin(a - math.pi / n))) * D
    m = smooth(0.022, 0.036, gap) * smooth(0.83, 0.815, D) * smooth(0.07, 0.1, D)
    ang = np.arctan2(Y, X)
    fib = noise((np.cos(ang) * 12, np.sin(ang) * 12, D * 2.5), 5, 2)
    return mix(c, rgb(flesh) + (rgb(light) - rgb(flesh)) * fib[..., None], m)


def gloss(c, g=0.4):
    return mix(c, rgb("ffffff"), np.exp(-(((X + 0.42) / 0.3) ** 2 + ((Y + 0.55) / 0.16) ** 2) * 1.4) * g)


def fruit(i):
    """blueberry, cherry, kumquat, lime, mangosteen, orange, apple, peach, dragonfruit, pineapple, melon, watermelon."""
    if i == 0:
        im = to_img(shade(mix(flat("4a5fc4"), rgb("8b9df0"), n3(2.5, 3)), 0.5))
        d = ImageDraw.Draw(im)
        for col, r in (("2c3a86", 0.36), ("6d80dc", 0.23)):
            d.polygon(
                [
                    px(
                        r * (1 if k % 2 else 0.62) * math.sin(k * math.pi / 5),
                        -0.62 + 0.75 * r * (1 if k % 2 else 0.62) * math.cos(k * math.pi / 5),
                    )
                    for k in range(10)
                ],
                fill=tup(col),
            )
        return im
    if i == 1:
        im = to_img(shade(flat("dc1f3f"), 0.5, 0.7))
        stem(im, [(0, -0.62), (0.08, -0.8), (0.24, -0.98)], 34, "6b8f34")
        leaf(im, 0.1, -0.78, 0.45, 0.55, 0.17)
        return im
    if i == 2:
        c = flat("ffb01f")
        for x, y, s in spots(60, 5, 0.02, 0.035, 0.93):
            c = mix(c, rgb("e88a00"), 0.6 * smooth(s, s * 0.5, np.hypot(X - x, Y - y)))
        im = to_img(shade(c, 0.62, 0.6))
        leaf(im, 0, -0.72, -0.35, 0.6, 0.17)
        leaf(im, 0, -0.72, 3.45, 0.5, 0.15, "459c36")
        return im
    if i == 3:
        return to_img(gloss(slice_("3f9b2f", "f1fbd3", "8fd63f", "c8f07a", 8)))
    if i == 4:
        im = to_img(shade(mix(flat("5b2350"), rgb("8a3a74"), n3(2.5, 8)), 0.5, 0.45))
        for a in (0.35, 2.79, 1.57, -0.25, 3.4):
            leaf(im, 0, -0.72, a, 0.42, 0.19, "8cc152")
        ImageDraw.Draw(im).ellipse([*px(-0.13, -0.86), *px(0.13, -0.66)], fill=tup("5d8f33"))
        return im
    if i == 5:
        return to_img(gloss(slice_("f58a12", "fff1d2", "ff9d1e", "ffc65a", 10)))
    if i == 6:
        c = mix(
            flat("e2202c"), rgb("ffb04a"), 0.75 * smooth(0.45, 1.1, Y + 0.35 * X + 0.3 * n3(7, 2, 3, 1, 0.15))
        )
        c = c * (1 - 0.45 * np.exp(-((X / 0.3) ** 2 + ((Y + 0.74) / 0.12) ** 2)))[..., None]
        im = to_img(shade(c, 0.55, 0.5))
        stem(im, [(0, -0.7), (0.03, -0.84), (0.1, -0.97)], 32)
        leaf(im, 0.06, -0.8, 0.1, 0.5, 0.15)
        return im
    if i == 7:
        c = mix(flat("ffd3a8"), rgb("ff7f93"), smooth(-0.5, 0.8, -X * 0.6 - Y * 0.5 + 0.6 * n3(2, 4) - 0.1))
        cr = np.abs(X - 0.3 + 0.32 * (Y - 0.1) ** 2)
        c = mix(c, rgb("d9536c"), 0.75 * smooth(0.035, 0.005, cr) * smooth(0.75, 0.3, Y))
        im = to_img(shade(c, 0.72, 0.35))
        leaf(im, 0.2, -0.78, 2.85, 0.62, 0.18)
        leaf(im, 0.2, -0.78, 0.35, 0.42, 0.14, "459c36")
        return im
    if i == 8:
        c = mix(flat("fdf7fb"), rgb("e5317f"), smooth(0.81, 0.84, D))
        c = mix(c, rgb("ffb3d2"), smooth(0.7, 0.82, D) * smooth(0.84, 0.81, D))
        for x, y, s in spots(150, 9, 0.016, 0.027, 0.74):
            c = mix(c, rgb("26202b"), smooth(s, s * 0.7, np.hypot((X - x) * 1.3, Y - y)))
        im = to_img(c)
        for k in range(10):
            a = k * math.pi / 5 + 0.3
            leaf(im, 0.84 * math.cos(a), 0.84 * math.sin(a), a + 1.2, 0.2, 0.055, "9ccc4a")
        return to_img(gloss(np.asarray(im.convert("RGB"), float), 0.3))
    if i == 9:
        B = 1 + 0.28 * D * D
        u, v = (X + Y) * B * 3.1, (X - Y) * B * 3.1
        fu, fv = np.abs(u % 1 - 0.5), np.abs(v % 1 - 0.5)
        c = mix(flat("ffc928"), rgb("b8740f"), smooth(0.4, 0.48, np.maximum(fu, fv)))
        c = mix(c, rgb("ffe98a"), 0.8 * smooth(0.3, 0.1, np.maximum(fu, fv)))
        c = mix(c, rgb("8f5a10"), smooth(0.09, 0.05, np.hypot(fu, fv)))
        im = to_img(shade(c, 0.62, 0.25))
        for a in (-2.75, -0.4, -2.3, -0.85, -1.57):
            leaf(im, 0, -0.62, a, 0.5, 0.13, "3f9d45" if a in (-2.3, -0.85) else "5fbf50")
        return im
    if i == 10:
        c = flat("c9d58a")
        w = 0.1
        q = (X * 5.5 + 3 * n3(2, 3, 3), Y * 5.5 + 3 * n3(2, 4, 3))
        best = np.full((2, S, S), 9.0)
        r = np.random.default_rng(2)
        J = r.random((40, 40, 2))  # net pattern of the peel
        ix, iy = np.floor(q[0]).astype(int), np.floor(q[1]).astype(int)
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                j = J[(ix + dx) % 40, (iy + dy) % 40]
                d = np.hypot(ix + dx + j[..., 0] - q[0], iy + dy + j[..., 1] - q[1])
                best = np.sort(np.concatenate([best, d[None]]), 0)[:2]
        c = mix(c, rgb("fbf6d8"), smooth(0.14, 0.05, best[1] - best[0]))
        im = to_img(shade(c, 0.6, 0.3))
        stem(im, [(-0.16, -0.9), (0, -0.86), (0.16, -0.9)], 30, "7d9a45")
        stem(im, [(0, -0.72), (0, -0.88)], 38, "7d9a45")
        return im
    lon = np.arctan2(X, Z + 1e-6 + 0.25)
    j = 0.22 * (n3(5, 12, 3) - 0.5)
    c = mix(flat("63bb4b"), rgb("17592c"), smooth(-0.12, 0.12, np.sin((lon + j) * 9.5) - 0.1))
    im = to_img(shade(c, 0.55, 0.4))
    stem(im, [(0, -0.86), (0.05, -0.93), (0.14, -0.97)], 26, "8a9a4a")
    return im


# ---- Faces ----
INK = "1b1b24"


def face(i):
    """wink, smile, tongue, surprise, sleepy, smug, hearts, angry, dizzy, sunglasses, sweat, crown."""
    im = to_img(gloss(flat(BALLS[i % 10]) * (1 - 0.18 * smooth(0.35, 1, Y * 0.8 + D * 0.35))[..., None], 0.5))
    d = ImageDraw.Draw(im)
    ink = tup(INK)
    W = 24

    def el(x, y, a, b, col):
        d.ellipse([*px(x - a, y - b), *px(x + a, y + b)], fill=col)

    def arc(x, y, a, b, s, e, w=W):
        P = [
            px(x + a * math.cos(math.radians(t)), y + b * math.sin(math.radians(t)))
            for t in np.linspace(s, e, 160)
        ]
        [d.ellipse([p[0] - w / 2, p[1] - w / 2, p[0] + w / 2, p[1] + w / 2], fill=ink) for p in P]

    def line(*P, w=W):
        d.line([px(*p) for p in P], fill=ink, width=w, joint="curve")
        [
            d.ellipse([px(*p)[0] - w / 2, px(*p)[1] - w / 2, px(*p)[0] + w / 2, px(*p)[1] + w / 2], fill=ink)
            for p in P
        ]

    def eye(x, y=0.2, r=0.125):
        el(x, y, r, r * 1.15, ink)
        el(x - r * 0.3, y - r * 0.4, r * 0.4, r * 0.4, (255, 255, 255, 255))

    E = 0.4
    EY = 0.2
    M = 0.5
    blush = Image.new("RGBA", im.size)
    b = ImageDraw.Draw(blush)
    bc = (255, 60, 90, 150) if i not in (0, 10) else (255, 205, 205, 170)
    for s in (-1, 1):
        b.ellipse([*px(s * 0.66 - 0.13, 0.36), *px(s * 0.66 + 0.13, 0.52)], fill=bc)
    im.alpha_composite(blush.filter(ImageFilter.GaussianBlur(7)))

    def smile(a=0.2, h=0.17):
        arc(0, M - 0.04, a, h, 10, 170)

    def openm(a=0.2, h=0.27):
        P = [px(a * math.cos(t), M - 0.06 + h * math.sin(t)) for t in np.linspace(0, math.pi, 40)]
        d.polygon(P, fill=tup("6b1530"))
        d.line(P + [P[0]], fill=ink, width=12, joint="curve")
        el(0, M + h * 0.55, a * 0.5, h * 0.2, tup("ff7d92"))

    if i == 0:
        eye(-E)
        arc(E, EY + 0.05, 0.13, 0.12, 200, 340)
        smile()
    if i == 1:
        eye(-E)
        eye(E)
        smile()
    if i == 2:
        eye(-E)
        eye(E)
        d.rounded_rectangle(
            [*px(-0.02, M + 0.06), *px(0.18, M + 0.32)], 38, fill=tup("ff6f8b"), outline=ink, width=9
        )
        smile(0.24, 0.14)
    if i == 3:
        eye(-E, r=0.15)
        eye(E, r=0.15)
        el(0, M + 0.07, 0.11, 0.14, ink)
        el(0, M + 0.1, 0.065, 0.08, tup("c23a55"))
    if i == 4:
        arc(-E, EY - 0.02, 0.14, 0.1, 15, 165)
        arc(E, EY - 0.02, 0.14, 0.1, 15, 165)
        el(0, M + 0.05, 0.08, 0.07, ink)
    if i == 5:
        eye(-E)
        eye(E)
        line((-0.56, 0.0), (-0.27, 0.06))
        line((0.27, 0.06), (0.56, 0.0))
        arc(0.04, M - 0.06, 0.22, 0.17, 20, 130)
    if i == 6:
        for s in (-1, 1):
            t = np.linspace(0, 2 * math.pi, 60)
            d.polygon(
                [
                    px(
                        s * E + 0.0115 * 16 * math.sin(a) ** 3,
                        EY
                        - 0.0115
                        * (13 * math.cos(a) - 5 * math.cos(2 * a) - 2 * math.cos(3 * a) - math.cos(4 * a)),
                    )
                    for a in t
                ],
                fill=tup("e0123c"),
            )
        openm()
    if i == 7:
        eye(-E, 0.24)
        eye(E, 0.24)
        line((-0.58, 0.02), (-0.24, 0.14), w=30)
        line((0.24, 0.14), (0.58, 0.02), w=30)
        arc(0, M + 0.2, 0.18, 0.13, 200, 340)
    if i == 8:
        for s in (-1, 1):
            d.line(
                [
                    px(s * E + 0.15 * t / 15 * math.cos(t), EY + 0.15 * t / 15 * math.sin(t))
                    for t in np.linspace(0, 15, 90)
                ],
                fill=ink,
                width=13,
                joint="curve",
            )
        d.line(
            [px(x, M + 0.06 + 0.05 * math.sin(x * 22)) for x in np.linspace(-0.24, 0.24, 40)],
            fill=ink,
            width=W,
            joint="curve",
        )
    if i == 9:
        line((-0.78, 0.1), (0.78, 0.1), w=20)
        for s in (-1, 1):
            d.pieslice([*px(s * 0.36 - 0.27, -0.17), *px(s * 0.36 + 0.27, 0.4)], 0, 180, fill=ink)
            line((s * 0.36 - 0.1, 0.26), (s * 0.36 - 0.02, 0.17), w=2)
            d.line(
                [px(s * 0.36 - 0.14, 0.24), px(s * 0.36 - 0.03, 0.15)], fill=(255, 255, 255, 200), width=12
            )
        arc(0.04, M, 0.2, 0.15, 10, 150)
    if i == 10:
        eye(-E)
        eye(E)
        d.line(
            [px(x, M + 0.08 + 0.035 * math.sin(x * 30)) for x in np.linspace(-0.2, 0.2, 40)],
            fill=ink,
            width=W,
            joint="curve",
        )
        d.polygon([px(0.72, -0.2), px(0.63, 0.0), px(0.81, 0.0)], fill=tup("8fdcff"))
        el(0.72, 0.03, 0.092, 0.09, tup("8fdcff"))
    if i == 11:
        arc(-E, EY + 0.06, 0.15, 0.16, 195, 345, 28)
        arc(E, EY + 0.06, 0.15, 0.16, 195, 345, 28)
        openm(0.27, 0.32)
        d.polygon(
            [
                px(*p)
                for p in [
                    (-0.32, -0.62),
                    (-0.38, -0.92),
                    (-0.17, -0.76),
                    (0, -0.97),
                    (0.17, -0.76),
                    (0.38, -0.92),
                    (0.32, -0.62),
                ]
            ],
            fill=tup("fff06a"),
            outline=tup("9a5b00"),
            width=9,
        )
        for x in (-0.18, 0, 0.18):
            el(x, -0.69, 0.035, 0.035, tup("e0123c"))
    return im


SKINS = {"planets": planet, "fruit": fruit, "faces": face}


def save(job):
    """Saves about as many pixels as a phone with a 1080 pixel wide screen shows."""
    skin, i = job
    picture = SKINS[skin](i)
    if not isinstance(picture, Image.Image):
        picture = to_img(picture)
    size = min(640, round(4 * 28 * 1.2**i))
    picture = picture.convert("RGB").resize((size, size), Image.LANCZOS)
    # Outside the ball nothing is visible. One color there makes the file smaller.
    y, x = np.mgrid[0:size, 0:size]
    outside = np.hypot(x + 0.5 - size / 2, y + 0.5 - size / 2) > size / 2 + 3
    pixels = np.array(picture)
    pixels[outside] = pixels[2, size // 2]
    picture = Image.fromarray(pixels).quantize(256, dither=Image.Dither.FLOYDSTEINBERG)
    picture.save(OUT / skin / f"{2**i}.png", optimize=True)


if __name__ == "__main__":
    for skin in SKINS:
        (OUT / skin).mkdir(parents=True, exist_ok=True)
    with Pool() as pool:
        pool.map(save, [(skin, i) for skin in SKINS for i in range(12)])
