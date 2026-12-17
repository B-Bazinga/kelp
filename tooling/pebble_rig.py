"""Draws Pebble from one posable model: no video, no shrinking, no stray pixels.

    python tooling/pebble_rig.py            every move at both sizes, into assets/pebble
    python tooling/pebble_rig.py look DIR   contact sheets to look at

The idea is the one behind Dead Cells: pose a model, then draw each frame through a pixel shader. The model is a
handful of soft shapes (signed distance fields) on bones. For every frame each shape is sampled once per art pixel,
lit in three flat tones, and given a one pixel line where it ends. Eyes, nose and mouth are small stamps on whole
pixels, so a face never smears. One palette serves every frame. Each sheet also gets a .json that Aseprite can open.
"""
import json, math, sys
from pathlib import Path
import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/pebble"
P = dict(line="#3b1a1a", soft="#6e3626", fur_d="#8e4b2d", fur="#b76f3d", fur_l="#d0915a", cream_d="#dfb389", cream="#f7e3bf", cream_l="#fff3d9", blush="#e8a27c", nose="#43191f", nose_l="#8a4a4d", eye="#241013", white="#ffffff", glint="#7a4436", tongue="#ea6f62", mouth="#6a2327",
    kelp_d="#6f6420", kelp="#a39330", kelp_l="#cbb94c", stone_d="#676c70", stone="#92989b", stone_l="#c3c8c9", gold_d="#c4701f", gold="#f2a33c", gold_l="#ffd283", pad_d="#b9b4ac", pad="#efe9dd", ink="#202b28", slate="#3a4a45", mint="#7fd6a8", foam="#f4f8f1", shell="#f0b7a4", shell_l="#fbdccb", shell_d="#c98476")
NAMES = list(P); COL = np.array([[int(P[n][i:i + 2], 16) for i in (1, 3, 5)] for n in NAMES], np.uint8); I = {n: i for i, n in enumerate(NAMES)}
FUR, CREAM, KELP, STONE, GOLD, PAD = [(a + "_d", a, a + "_l") for a in ("fur", "cream", "kelp", "stone", "gold")] + [("pad_d", "pad", "white")]
PAW = FUR; LIGHT = np.array([-0.52, -0.66, 0.54])
mix = lambda a, b, t: a + (b - a) * t
ease = lambda t: t * t * (3 - 2 * t)
def keys(t, *k):
    """Smooth value at t from (time, value) pairs. Values may be tuples."""
    if t <= k[0][0]: return k[0][1]
    for (a, u), (b, v) in zip(k, k[1:]):
        if t <= b: f = ease((t - a) / (b - a)); return tuple(mix(p, q, f) for p, q in zip(u, v)) if isinstance(u, tuple) else mix(u, v, f)
    return k[-1][1]

# ---------------------------------------------------------------- shapes
def ell(cx, cy, rx, ry, a=0.0):
    c, s = math.cos(a), math.sin(a)
    def f(x, y):
        u, v = x - cx, y - cy; u, v = u * c + v * s, v * c - u * s; k = np.sqrt((u / rx) ** 2 + (v / ry) ** 2); g = np.sqrt((u / rx ** 2) ** 2 + (v / ry ** 2) ** 2) + 1e-9; return k * (k - 1) / g
    return f
def cap(ax, ay, bx, by, ra, rb):
    """A rounded limb, ra wide at one end and rb at the other."""
    dx, dy = bx - ax, by - ay; L = dx * dx + dy * dy + 1e-9
    def f(x, y): t = np.clip(((x - ax) * dx + (y - ay) * dy) / L, 0, 1); return np.hypot(x - ax - dx * t, y - ay - dy * t) - (ra + (rb - ra) * t)
    return f
def join(k, *fs):
    def f(x, y):
        d = fs[0](x, y)
        for g in fs[1:]: e = g(x, y); h = np.clip(0.5 + 0.5 * (e - d) / k, 0, 1); d = e + (d - e) * h - k * h * (1 - h)
        return d
    return f
both = lambda a, b: (lambda x, y: np.maximum(a(x, y), b(x, y)))
less = lambda a, b: (lambda x, y: np.maximum(a(x, y), -b(x, y)))
def chain(pts, radii): return join(1.5, *[cap(*pts[i], *pts[i + 1], radii[i], radii[i + 1]) for i in range(len(pts) - 1)])
def turn(f, a, px, py, dx=0.0, dy=0.0):
    """The same shape turned by a about a point, then moved."""
    c, s = math.cos(a), math.sin(a)
    def g(x, y): u, v = x - px - dx, y - py - dy; return f(u * c + v * s + px, v * c - u * s + py)
    return g

class Art:
    """k is art pixels per unit. Pebble stands 100 units tall with his feet at (0, 0), y going down."""
    def __init__(s, w, h, ox, oy, k): s.w, s.h, s.ox, s.oy, s.k = w, h, ox, oy, k; s.a = np.full((h, w), -1, np.int16); s.x, s.y = np.meshgrid((np.arange(w) + 0.5 - ox) / k, (np.arange(h) + 0.5 - oy) / k); s.big = k > 0.75
    def part(s, f, ramp, line="line", inner="soft", round_=9.0, lo=0.12, hi=0.86, only=None, flat=False, edge=True):
        """Fills a shape in three tones and draws its edge: `line` against nothing, `inner` over what is already there."""
        d = f(s.x, s.y); m = d < 0
        if only is not None: m &= only
        if not m.any(): return m
        e = 0.6; gx, gy = f(s.x + e, s.y) - f(s.x - e, s.y), f(s.x, s.y + e) - f(s.x, s.y - e); n = np.hypot(gx, gy) + 1e-9; t = np.clip(1 + d / round_, 0, 1); v = (gx / n * LIGHT[0] + gy / n * LIGHT[1]) * t + np.sqrt(1 - t * t) * LIGHT[2]
        if edge:
            near = np.zeros_like(m); near[1:] |= m[:-1]; near[:-1] |= m[1:]; near[:, 1:] |= m[:, :-1]; near[:, :-1] |= m[:, 1:]; near &= ~m; e0 = near & (s.a < 0); s.a[e0] = I[line]
            if inner: e1 = near & ~e0 & (s.a != I["line"]); s.a[e1] = I[inner]
        s.a[m] = I[ramp[1]]
        if not flat: s.a[m & (v < lo)] = I[ramp[0]]; s.a[m & (v > hi)] = I[ramp[2]]
        return m
    def px(s, x, y): return int(round(s.ox + x * s.k - 0.5)), int(round(s.oy + y * s.k - 0.5))
    def dot(s, i, j, c):
        if 0 <= i < s.w and 0 <= j < s.h: s.a[j, i] = I[c]
    def stamp(s, i, j, rows, key):
        """Rows of letters, with their middle on pixel (i, j)."""
        h, w = len(rows), max(map(len, rows))
        for y, r in enumerate(rows):
            for x, c in enumerate(r):
                if c in key: s.dot(i - w // 2 + x, j - h // 2 + y, key[c])
    def image(s): o = np.zeros((s.h, s.w, 4), np.uint8); m = s.a >= 0; o[m, :3] = COL[s.a[m]]; o[m, 3] = 255; return Image.fromarray(o)

# ---------------------------------------------------------------- the face
EYE = {True: {"open": ["_eeee_", "eeeeee", "ewweee", "ewweee", "eeeeee", "eeeeee", "eeeeee", "eeegge", "_eeee_"], "wide": ["_eeee_", "eeeeee", "ewwwee", "ewwwee", "ewwwee", "eeeeee", "eeeeee", "eeeeee", "eeegge", "_eeee_"], "half": ["llllll", "ewweee", "eeeeee", "eeegge", "_eeee_"], "shut": ["e____e", "_eeee_"], "glad": ["_eeee_", "ee__ee", "e____e"]},
       False: {"open": ["_e_", "ewe", "eee", "eee", "_e_"], "wide": ["_ee_", "ewwe", "ewwe", "eeee", "_ee_"], "half": ["lll", "ewe", "_e_"], "shut": ["e_e", "_e_"], "glad": ["_e_", "e_e"]}}
KEY = dict(e="eye", w="white", g="glint", l="soft", n="nose", h="nose_l", m="mouth", t="tongue", k="line", b="blush")
def face(s, at, eyes="open", mouth="smile", look=(0, 0), brow=0.0, side=1.0):
    """`at` turns a place on the head into a place on the canvas. Everything here sits on whole pixels."""
    b = s.big; e = EYE[b][eyes]; gap = 13.5 if b else 13
    for d in (-1, 1):
        i, j = s.px(*at(d * gap + look[0], -71 + look[1])); s.stamp(i, j, [r if d < 0 or eyes != "half" else r for r in e], KEY)
        if b:
            u, v = s.px(*at(d * 21 + look[0] * 0.6, -61 + look[1])); s.stamp(u, v, ["bbbb", "_bb_"] if d > 0 else ["bbbb", "_bb_"], KEY)
            u, v = s.px(*at(d * (gap + 0.5) + look[0], -82.5 + look[1] - brow)); s.stamp(u, v, ["_ll", "l__"] if d < 0 else ["ll_", "__l"], KEY)
    i, j = s.px(*at(look[0] * 1.25, -64.5 + look[1])); s.stamp(i, j, ["_nnnnnnn_", "nnhhnnnnn", "nnnnnnnnn", "_nnnnnnn_", "__nnnnn__", "____n____"] if b else ["_nnn_", "nhnnn", "_nnn_"], KEY)
    i, j = s.px(*at(look[0] * 1.2, (-56 if b else -57) + look[1]))
    M = {True: {"smile": ["k_____k_____k", "_k___k_k___k_", "__kkk___kkk__"], "open": ["k_________k", "_kkkkkkkkk_", "_kmmmmmmmk_", "__kmtttmk__", "___kkkkk___"], "small": ["_k___k_", "__kkk__"], "yawn": ["___kkkkk___", "__kmmmmmk__", "_kmmmmmmmk_", "_kmmmmmmmk_", "_kmmtttmmk_", "__kmtttmk__", "___kkkkk___"], "o": ["_kkk_", "kmmmk", "kmmmk", "_kkk_"], "grit": ["_kkkkkkk_", "k_______k"]},
         False: {"smile": ["k__k__k", "_kk_kk_"], "open": ["kkkkk", "kmttk", "_kkk_"], "small": ["k__k", "_kk_"], "yawn": ["_kkk_", "kmmmk", "kmttk", "_kkk_"], "o": ["kk", "kk"], "grit": ["_kkkk_"]}}[b][mouth]
    s.stamp(i, j + (len(M) // 2 if mouth in ("open", "yawn") else 0), M, KEY)

# ---------------------------------------------------------------- standing up
def reach(sx, sy, hx, hy, a, b, out):
    """Where the elbow goes, for an arm from the shoulder to the hand. `out` is the side it bends to."""
    dx, dy = hx - sx, hy - sy; d = min(math.hypot(dx, dy), a + b - 0.01); d = max(d, abs(a - b) + 0.01); base = math.atan2(dy, dx); c = math.acos(max(-1, min(1, (a * a + d * d - b * b) / (2 * a * d)))); ang = base + c * out; return sx + a * math.cos(ang), sy + a * math.sin(ang)
def stand(s, head=(0, 0), tilt=0.0, sway=0.0, squash=0.0, left=(-14, -36), right=(11, -36), tail=0.0, eyes="open", mouth="smile", look=(-3, 0), stone=True, phones=None, feet=(0, 0), lift=0.0, prop=None, brow=0.0, ears=0.0, hands_front=(True, True)):
    """One standing frame. Hands are places on the canvas; everything else is an offset from rest."""
    q = 1 / s.k; snap = lambda v: round(v / q) * q; hx, hy = snap(head[0] + sway), snap(head[1] + squash * 1.6 - lift); bx, by = snap(sway * 0.6), snap(-lift); b = s.big
    # Tail, behind everything.
    t = [(10, -11)] + [(10 + 9 * i, -9 + math.sin(tail + i * 0.75) * 1.9 * i - 0.75 * i * i * 0.5) for i in range(1, 5)]; s.part(chain([(x + bx, min(y, -3.5) + by) for x, y in t], [9.5, 9, 8, 6.4, 4]), FUR, round_=7)
    for i, d in enumerate((-1, 1)):
        u = snap(feet[i]); f = join(4, ell(d * 13.5, -9 - u - lift, 9.5, 8.5), ell(d * 14.5 - 1, -4.2 - u - lift, 10.5, 4.6)); s.part(f, FUR, round_=7, hi=0.93)
        if b:
            for k in (-3.6, 0.4, 4.4): x, y = s.px(d * 14.5 - 1 + k, -2.6 - u - lift); s.dot(x, y, "soft"); s.dot(x, y - 1, "soft")
    body = join(9, ell(bx * 1.3, -44 + by + squash, 18.5, 14), ell(bx * 0.7, -22.5 + by + squash * 0.5, 23 + squash * 0.5, 19.5 - squash * 0.4)); m = s.part(body, FUR, round_=13, lo=0.2)
    belly = join(7, ell(bx * 1.3 - 2, -42 + by + squash, 12.5, 12), ell(bx * 0.7 - 2, -23 + by + squash * 0.5, 16.5, 17)); s.part(belly, CREAM, inner=None, round_=12, lo=0.10, hi=0.97, only=m, edge=False)
    # The kelp he ties himself down with, wound once round.
    wrap = lambda x, y: np.abs(y - (-19 + by + squash * 0.5 - (x - bx) * 0.17 + ((x - bx) / 24) ** 2 * 1.5)) - 2.7; ring = lambda x, y: np.maximum(wrap(x, y), body(x, y) - 1.2); near = s.part(ring, KELP, round_=2.6, lo=0.30, hi=0.80)
    if b:
        for k in range(-20, 22, 7): x, y = s.px(bx + k, -19 + by + squash * 0.5 - k * 0.17 + (k / 24) ** 2 * 1.5); s.dot(x, y, "kelp_d"); s.dot(x + 1, y - 1, "kelp_d")
    # An arm that is not in front goes behind the head.
    def arm(i, where):
        d = (-1, 1)[i]; hxy = (left, right)[i]; sx, sy = d * 16.5 + bx * 1.3, -47 + by + squash; ex, ey = reach(sx, sy, *hxy, 12.5, 12, -d if hxy[1] > sy - 6 else d if abs(hxy[0]) < 20 else -d); limb = join(2.5, cap(sx, sy, ex, ey, 6.6, 5.9), cap(ex, ey, *hxy, 5.9, 4.7), ell(*hxy, 5.4, 5.2)); s.part(limb, FUR, round_=7, lo=0.16, hi=0.9)
        if b and where == "pad": x, y = s.px(*hxy); s.stamp(x, y + 1, ["_n_n_", "_____", "_nnn_", "_nnn_"], KEY)
        elif b:
            for k in (-2, 0, 2): x, y = s.px(hxy[0] - d * 4.4, hxy[1] + k * 1.2); s.dot(x, y, "soft")
    for i in (0, 1):
        if not hands_front[i]: arm(i, "pad" if (left, right)[i][1] < -62 and not phones else "")
    if prop: prop(s, "low", bx, by)
    # Head: the skull, the cheeks and the ears move as one.
    cx, cy = 0.0, -52.0; c, sn = math.cos(tilt), math.sin(tilt)
    at = lambda x, y: (cx + (x - cx) * c - (y - cy) * sn + hx, cy + (x - cx) * sn + (y - cy) * c + hy); mv = lambda f: turn(f, tilt, cx, cy, hx, hy)
    for d in (-1, 1): s.part(mv(ell(d * 25.5, -85 - ears * (d > 0), 6.6, 6.8)), FUR, round_=6); s.part(mv(ell(d * 26.2, -83.8 - ears * (d > 0), 3.1, 3.4)), ("fur_d",) * 3, inner=None, edge=False, flat=True)
    skull = join(8, ell(0, -76, 27.5, 22.5), ell(0, -64, 30.5, 15)); hm = s.part(mv(skull), FUR, round_=16, lo=0.16, hi=0.885)
    lx = look[0]; snout = join(5, ell(-20 + lx * 0.7, -58.5, 15.5, 12.5), ell(20 + lx * 0.7, -58.5, 15.5, 12.5), ell(lx, -54, 22, 10), ell(lx * 1.15, -63, 9, 6)); s.part(mv(snout), CREAM, inner=None, round_=9, lo=-0.12, hi=0.99, only=hm, edge=False)
    face(s, at, eyes, mouth, look, brow)
    if phones is not None: headphones(s, mv, phones)
    if stone: x, y = (left[0] + 12.3 + bx, left[1] - 1.5) if hands_front[0] else (0, -38); s.part(join(3, ell(x, y - 1, 8.2, 8), ell(x - 0.5, y + 2, 9.2, 7)), STONE, round_=8, lo=0.25, hi=0.84)
    if prop: prop(s, "mid", bx, by)
    for i in (0, 1):
        if hands_front[i]: arm(i, "pad" if (left, right)[i][1] < -62 and not phones else "")
    if prop: prop(s, "top", bx, by)
def headphones(s, mv, up):
    """`up` is how far they still are above his head."""
    band = lambda x, y: np.abs(np.sqrt(((x) / 31.5) ** 2 + ((y + 72 + up) / 29.5) ** 2) - 1) * 30 - 1.9; s.part(mv(both(band, lambda x, y: y + 72 + up)), GOLD, round_=2.4, lo=0.1, hi=0.7)
    for d in (-1, 1): s.part(mv(ell(d * 30.5, -69 - up, 4.4, 9.4)), PAD, round_=4, hi=0.95); s.part(mv(ell(d * 34, -69 - up, 4.2, 8)), GOLD, round_=5, lo=0.2, hi=0.8)

# ---------------------------------------------------------------- on his back in the water
def floating(s, t, eyes="shut", mouth="smile", bob=0.0, stone=True, paws=0.0, zs=None, breath=0.0):
    """Head to the left, feet to the right, belly up, as sea otters rest. The water line is y = 0."""
    q = 1 / s.k; by = round(bob / q) * q; b = s.big; wag = math.sin(t) * 2.2
    s.part(chain([(44, -1 + by), (56, -3 + by - wag * 0.4), (68, -7 + by - wag), (78, -13 + by - wag * 1.7)], [7.5, 6.5, 5, 3]), FUR, round_=6)
    for d, x in ((0, 45), (1, 51)): s.part(join(3, ell(x, -11 + by - d * 1.2 + wag * 0.3 * (1 if d else -1), 5.2, 7.4, -0.25), ell(x + 2, -16 + by - d + wag * 0.3 * (1 if d else -1), 5.4, 4, -0.2)), FUR, round_=5)
    body = join(9, ell(-2, -3 + by, 23, 13 + breath * 0.5), ell(24, -2 + by, 24, 12 + breath)); m = s.part(body, FUR, round_=12, lo=-0.05)
    s.part(join(6, ell(2, -11 + by, 20, 7 + breath * 0.5), ell(26, -10 + by, 18, 6.5 + breath)), CREAM, inner=None, round_=9, lo=-0.05, hi=0.97, only=m, edge=False)
    s.part(lambda x, y: np.maximum(np.abs(x - 22 - (y + 8) * 0.22) - 2.8, body(x, y) - 1.2), KELP, round_=2.6, lo=0.25, hi=0.8)
    if stone: s.part(ell(3.8, -18.5 + by - breath, 8.6, 7), STONE, round_=7, lo=0.22, hi=0.84)
    # His head, seen from the side the chin is on.
    cx, cy = -33, -14 + by; s.part(ell(cx - 13, cy - 13.5, 5.2, 5.4), FUR, round_=5); s.part(ell(cx - 13.4, cy - 12.7, 2.4, 2.6), ("fur_d",) * 3, inner=None, edge=False, flat=True)
    hm = s.part(join(8, ell(cx, cy, 21.5, 17.5), ell(cx + 4, cy + 3, 21, 13.5)), FUR, round_=13, lo=0.08, hi=0.885); s.part(join(5, ell(cx + 10, cy + 5.5, 15, 9.5), ell(cx - 3, cy + 8, 13, 7.5)), CREAM, inner=None, round_=8, lo=-0.1, hi=0.99, only=hm, edge=False)
    e = EYE[b][eyes]
    for dx in (-5.5, 12.5): i, j = s.px(cx + dx, cy - 2.5); s.stamp(i, j, e, KEY)
    i, j = s.px(cx + 5.5, cy + 2.5); s.stamp(i, j, ["_nnnn_", "nhhnnn", "_nnnn_"] if b else ["nhn", "_n_"], KEY); i, j = s.px(cx + 5.5, cy + 8.5); s.stamp(i, j, (["k___k___k", "_kkk_kkk_"] if mouth == "smile" else ["_kkk_", "_kmk_", "_kkk_"]) if b else (["k_k_k", "_k_k_"] if mouth == "smile" else ["kk"]), KEY)
    if b: i, j = s.px(cx - 8, cy + 5); s.stamp(i, j, ["bbb"], KEY)
    for hx, d in ((-7.5, -1), (15, 1)): p = math.sin(t * 2 + d) * paws; s.part(join(3, cap(hx - d * 0 + (3 if d > 0 else -5), -6 + by, hx, -15.5 + by - breath + p, 5.6, 4.6), ell(hx + d * -1.6, -17 + by - breath + p, 5, 4.6)), FUR, round_=6, lo=0.1, hi=0.9)
    if zs is not None:
        for n in range(2):
            u = (zs + n * 0.5) % 1; x, y = s.px(cx + 10 + u * 13 + math.sin(u * 6) * 2, cy - 18 - u * 17); z = (["zzzz", "__z_", "_z__", "zzzz"] if u > 0.4 else ["zzz", "_z_", "zzz"]) if b else (["zzz", "_z_", "zzz"] if u > 0.35 else ["zz", "zz"])
            if 0.06 < u < 0.94: s.stamp(x, y, z, dict(z="foam"))

# ---------------------------------------------------------------- swimming
def swimming(s, t):
    """To the right, a wave running down his back."""
    w = lambda x: math.sin(t - x * 0.045) * mix(5.5, 1.2, min(1, max(0, (x + 60) / 80))); pts = [(x, w(x) - 10) for x in range(-62, 30, 9)]; r = [3, 4.4, 6, 8, 10.5, 12.5, 13.5, 14, 14, 13.5, 13]; 
    for d in (1, 0): k = t * 1.0 + d * 2.6; x0, y0 = -22, -6 + w(-22); s.part(cap(x0, y0, x0 - 13 + math.cos(k) * 4, y0 + 9 + math.sin(k) * 5, 6, 4.6), FUR, round_=6)
    k = t + 1.2; s.part(cap(17, -5 + w(17), 14 + math.cos(k) * 8, 8 + math.sin(k) * 4, 5.6, 4.6), ("fur_d", "fur_d", "fur"), round_=6)
    body = join(7, *[cap(*pts[i], *pts[i + 1], r[i], r[i + 1]) for i in range(len(pts) - 1)]); m = s.part(body, FUR, round_=12, lo=0.02, hi=2); s.part(lambda x, y: np.maximum(body(x, y) + 2.2, (y + 7.6 - np.interp(x, [p[0] for p in pts], [p[1] - 2 for p in pts]) + (np.abs(x + 4) / 34) ** 2 * 6)), ('fur_l',) * 3, inner=None, only=m, edge=False, flat=True); s.part(lambda x, y: np.maximum(body(x, y) + 0.5, -(y + 4 - np.interp(x, [p[0] for p in pts], [p[1] + 10 for p in pts]))), CREAM, inner=None, round_=8, lo=-0.5, hi=2, only=m, edge=False)
    ww = w(-6); s.part(lambda x, y: np.maximum(np.abs(x + 8 - (y + 10) * 0.2) - 2.8, body(x, y) - 1.2), KELP, round_=2.6, lo=0.25, hi=0.8)
    hy = round(math.sin(t - 2.2) * 1.4 * s.k) / s.k - 18; cx = 42; s.part(ell(cx - 13, hy - 11, 5, 5.2), FUR, round_=5); s.part(ell(cx - 13.4, hy - 10.4, 2.3, 2.5), ("fur_d",) * 3, inner=None, edge=False, flat=True)
    hm = s.part(join(8, ell(cx, hy, 20, 16), ell(cx + 6, hy + 4, 17, 11)), FUR, round_=13, lo=0.1, hi=0.88); s.part(join(5, ell(cx + 12, hy + 7, 14, 9), ell(cx - 1, hy + 10, 14, 6)), CREAM, inner=None, round_=8, lo=-0.2, hi=2, only=hm, edge=False)
    e = EYE[s.big]["open"]; i, j = s.px(cx + 3, hy - 2.5); s.stamp(i, j, e, KEY); i, j = s.px(cx + 21.5, hy + 0.5); s.stamp(i, j, ["_nnnn", "nhnnn", "nnnnn", "_nnn_"] if s.big else ["nhn", "nnn"], KEY); i, j = s.px(cx + 14, hy + 8); s.stamp(i, j, ["k______", "_kk__k_", "___kk__"] if s.big else ["k__k", "_kk_"], KEY)
    k = t + 3.4; s.part(cap(25, -5 + w(25), 27 + math.cos(k) * 10, 8 + math.sin(k) * 4.5, 6.4, 5.2), FUR, round_=6, lo=0.1)

# ---------------------------------------------------------------- moves: name -> (frames, per second, loops, draw(art, 0..1))
TAU = math.tau
def blink(t, at): return any(abs(t - a) < 0.02 for a in at)
def idle(s, t): br = math.sin(t * TAU * 2); stand(s, squash=br * 0.75, tail=math.sin(t * TAU) * 0.9 + 0.4, eyes="shut" if blink(t, (0.3, 0.36, 0.78)) else "open", look=keys(t, (0.0, (-3, 0)), (0.42, (-3, 0)), (0.5, (2, 0)), (0.7, (2, 0)), (0.82, (-3, 0))), ears=2.2 if 0.55 < t < 0.6 else 0, left=(-14, -36 + br * 0.5), right=(10.5, -36 + br * 0.5), tilt=keys(t, (0.4, 0.0), (0.52, 0.05), (0.7, 0.05), (0.84, 0.0)))
def wave(s, t):
    a = keys(t, (0, 0.0), (0.16, 1.0), (0.84, 1.0), (1, 0.0)); sw = math.sin((t - 0.16) * TAU * 4.4) * (0.16 < t < 0.84); rest, high = (10.5, -36), (36.5 + sw * 5, -73 - abs(sw) * 1.5)
    stand(s, right=(mix(rest[0], high[0], a), mix(rest[1], high[1], a) - math.sin(a * math.pi) * -4), left=(-13, -36), tilt=-0.075 * a, eyes="shut" if blink(t, (0.07, 0.93)) else "glad" if 0.36 < t < 0.6 else "open", mouth="open" if 0.14 < t < 0.88 else "smile", squash=math.sin(t * TAU * 2) * 0.7, tail=math.sin(t * TAU * 3) * 1.1 * a, look=(-3 + 2 * a, 0), brow=1.5 * a, hands_front=(True, a < 0.5))
def groove(s, t): b = abs(math.sin(t * TAU)); d = math.sin(t * TAU); stand(s, lift=b * 5, squash=(1 - b) * 2.4 - 0.8, sway=d * 3, tilt=d * 0.075, left=(-33 - b * 3, -48 - b * 17), right=(33 + b * 3, -48 - b * 17), stone=False, eyes="glad", mouth="open", tail=math.sin(t * TAU * 2) * 1.3, look=(-1, 0), feet=(max(0, d) * 2.5, max(0, -d) * 2.5), hands_front=(False, False))
def dance(s, t): d = math.sin(t * TAU); b = abs(math.cos(t * TAU)); stand(s, sway=d * 4.2, squash=b * 1.9 - 0.5, tilt=d * 0.1, left=(-15 + d * 3, -35 - max(0, d) * 9), right=(15 + d * 3, -35 - max(0, -d) * 9), stone=False, phones=0.0, eyes="glad", mouth="smile" if d < 0.55 else "open", tail=math.sin(t * TAU + 0.6) * 1.5, look=(d * 2.5 - 0.5, 0), feet=(max(0, d) * 3.4, max(0, -d) * 3.4))
def phones(s, t):
    u = keys(t, (0.0, 34.0), (0.12, 34.0), (0.5, 0.0), (1, 0.0)); a = keys(t, (0, 0.0), (0.12, 1.0), (0.58, 1.0), (0.78, 0.0)); y = keys(t, (0, -36.0), (0.12, -100.0), (0.5, -68.0), (0.58, -68.0), (0.8, -35.0)); x = keys(t, (0, 12.0), (0.12, 33.0), (0.58, 35.0), (0.8, 15.0))
    stand(s, left=(-x, y), right=(x, y), stone=False, phones=u if t > 0.07 else None, eyes="open" if t < 0.46 else "shut" if t < 0.54 else "glad", mouth="open" if 0.1 < t < 0.46 else "smile", look=(-1, -1.5 * a * (t < 0.46)), squash=keys(t, (0.44, 0.0), (0.52, 2.6), (0.64, -0.8), (0.74, 0.0)), tail=math.sin(t * TAU * 2), brow=1.5 * a, hands_front=(t > 0.3, t > 0.3))
def desk(t):
    """A small laptop with a kelp leaf on the lid."""
    def f(s, when, bx, by):
        if when != "top": return
        y = -25; lid = lambda u, v: np.maximum(np.abs(u - bx) - 19, np.abs(v - (y - 8)) - 8.5); s.part(lid, ("slate", "slate", "slate"), flat=True); s.part(lambda u, v: np.maximum(np.abs(u - bx) - 23, np.abs(v - (y + 2.2)) - 1.9), ("stone_d", "stone", "stone_l"), flat=True); i, j = s.px(bx, y - 8); s.stamp(i, j, ["_gg", "ggg", "gg_", "g__"] if s.big else ["gg", "g_"], dict(g="mint" if int(t * 12) % 4 else "kelp_l"))
    return f
def work(s, t): a, b = math.sin(t * TAU * 4), math.sin(t * TAU * 4 + 2.2); stand(s, left=(-21, -29 - max(0, a) * 3.6), right=(21, -29 - max(0, b) * 3.6), stone=False, prop=desk(t), eyes="shut" if blink(t, (0.42,)) else "half" if t < 0.7 else "open", mouth="small", look=(keys(t, (0, -4.0), (0.22, 3.0), (0.26, 3.0), (0.48, -4.0), (0.52, -4.0), (0.74, 3.0), (0.8, 3.0), (1, -4.0)), 2.5), squash=math.sin(t * TAU * 2) * 0.5, tail=math.sin(t * TAU) * 1.2, head=(0, 2.0), hands_front=(True, True))
def nap(s, t):
    y = keys(t, (0, 0.0), (0.12, 0.0), (0.26, 1.0), (0.46, 1.0), (0.58, 0.0), (1, 0.0)); n = keys(t, (0.6, 0.0), (0.78, 1.0), (0.9, 1.0), (1, 0.0)); stand(s, tilt=-0.05 * y + 0.12 * n, head=(n * 2, -1.5 * y + 4 * n), right=(mix(10.5, 7, y), mix(-36, -53, y)), left=(-13, -36), eyes="half" if t < 0.16 or 0.5 < t < 0.68 or t > 0.94 else "shut", mouth="yawn" if 0.2 < t < 0.5 else "small", squash=-1.2 * y + 1.6 * n, tail=math.sin(t * TAU) * 0.6, look=(-2, 1.5 * n))
SIZES = {"": 0.96, "_s": 0.58}
FRONT = (128, 146, 58, 136)  # width, height, where his feet are: in units, around the whole reach
MOVES = {"idle": (48, 12, True, FRONT, idle), "wave": (40, 16, False, FRONT, wave), "groove": (20, 18, True, FRONT, groove), "dance": (26, 18, True, FRONT, dance), "phones": (34, 16, False, FRONT, phones), "work": (40, 14, True, FRONT, work), "nap": (52, 12, True, FRONT, nap),
    "float": (48, 12, True, (160, 76, 64, 52), lambda s, t: floating(s, t * TAU, eyes="open" if 0.45 < t < 0.8 and not blink(t, (0.62,)) else "shut", bob=0, breath=math.sin(t * TAU) * 0.8, paws=0.7)),
    "sleep": (40, 8, True, (160, 76, 64, 52), lambda s, t: floating(s, t * TAU, eyes="shut", stone=False, breath=math.sin(t * TAU) * 1.1, zs=t)),
    "swim": (24, 18, True, (150, 76, 78, 50), lambda s, t: swimming(s, t * TAU))}

def draw(name, size):
    n, fps, loop, (w, h, ox, oy), f = MOVES[name]; k = SIZES[size]; out = []
    for i in range(n): a = Art(math.ceil(w * k), math.ceil(h * k), round(ox * k), round(oy * k), k); f(a, i / n if loop else i / (n - 1)); out.append(a.image())
    return out
def sheet(name, size, atlas):
    fr = draw(name, size); n, fps, loop, (w, h, ox, oy), _ = MOVES[name]; k = SIZES[size]; boxes = [f.getbbox() for f in fr]; l, t = min(b[0] for b in boxes), min(b[1] for b in boxes); r, b = max(b[2] for b in boxes), round(oy * k) + 2 if h == FRONT[1] else max(b[3] for b in boxes); W, H = r - l, b - t
    o = Image.new("RGBA", (W * n, H)); [o.paste(f.crop((l, t, r, b)), (i * W, 0)) for i, f in enumerate(fr)]; px = np.asarray(o); at = np.zeros(px.shape[:2], np.uint8)
    for i, c in enumerate(COL): at[(px[..., :3] == c).all(-1) & (px[..., 3] > 0)] = i + 1
    pal = Image.fromarray(at, "P"); pal.putpalette([0, 0, 0] + COL.flatten().tolist()); pal.save(OUT / f"{name}{size}.png", optimize=True, transparency=0)
    atlas[name + size] = dict(file=f"{name}{size}.png", frames=n, width=W, height=H, fps=float(fps), loop=loop, x=l, y=t, mid=round((l + r) / 2 - round(ox * k), 1) if h == FRONT[1] else 0.0, sea=b - round(oy * k))
    json.dump(dict(frames=[dict(filename=f"{name} {i}", frame=dict(x=i * W, y=0, w=W, h=H), duration=round(1000 / fps)) for i in range(n)], meta=dict(app="pebble_rig.py", image=f"{name}{size}.png", format="RGBA8888", size=dict(w=W * n, h=H), scale="1")), open(OUT / f"{name}{size}.json", "w"))
def look(d, names, size="", zoom=4, count=8):
    for name in names: fr = draw(name, size); pick = [fr[int(i * len(fr) / count)] for i in range(count)]; w, h = pick[0].size; c = count // 2 if count > 4 else count; o = Image.new("RGB", (w * c * zoom, h * -(-count // c) * zoom), "#0e1a17"); [o.paste(p.resize((w * zoom, h * zoom), 0), ((i % c) * w * zoom, (i // c) * h * zoom), p.resize((w * zoom, h * zoom), 0)) for i, p in enumerate(pick)]; o.save(f"{d}/{name}{size}.png")
if __name__ == "__main__":
    if len(sys.argv) > 2 and sys.argv[1] == "look": look(sys.argv[2], sys.argv[4:] or list(MOVES), "" if len(sys.argv) < 4 or sys.argv[3] == "L" else "_s", 4 if len(sys.argv) < 4 or sys.argv[3] == "L" else 6)
    else:
        atlas = json.load(open(OUT / "atlas.json"))
        for name in MOVES:
            for size in SIZES: sheet(name, size, atlas)
        json.dump(atlas, open(OUT / "atlas.json", "w"), indent=1); print(sum((OUT / f"{n}{z}.png").stat().st_size for n in MOVES for z in SIZES) // 1024, "KB")
