"""Gives Pebble's original films twice the pixels, without changing a single movement.

    python tooling/sharpen.py               reads the redrawn key poses (assets/raw/nb/*_out.png) and writes assets/pebble
    python tooling/sharpen.py idle float    the same for some of the moves

Nano Banana 3 redrew 24 key poses of the original Pebble on exactly twice the grid. This script follows every
original frame back to the key poses nearest to it and fetches the finer pixels from there. Position, timing and
shape come from the original frame, so nothing is invented between the poses. (opencv, numpy, Pillow, scipy)
"""

import json
import sys
from pathlib import Path

import cv2
import numpy as np
from PIL import Image
from scipy import ndimage as nd

ROOT = Path(__file__).resolve().parent.parent
NB, SRC, OUT = ROOT / "assets/raw/nb", ROOT / "assets/raw/pebble", ROOT / "assets/pebble"
ATLAS = json.loads((SRC / "atlas.json").read_text())
KEYS = json.loads((NB / "keys.json").read_text())
W, H, PAD = 224, 128, 10
BACK = np.array([128, 160, 150], "uint8")
GROUPS = {"idle": "body", "wave": "body", "groove": "body", "phones": "music", "dance": "music", "work": "sit", "nap": "sit", "sleep": "sit", "float": "float", "swim": "swim"}


def frame(k, i):
    m = ATLAS[k]
    return np.asarray(Image.open(SRC / m["file"]).convert("RGBA").crop((i * m["width"], 0, (i + 1) * m["width"], m["height"])))


def place(f, x, y, z=1):
    c = np.zeros((H * z, W * z, 4), "uint8")
    c[y * z : y * z + f.shape[0], x * z : x * z + f.shape[1]] = f
    return c


def on_canvas(k, i):
    m = ATLAS[k]
    return place(frame(k, i), m["x"] + PAD, m["y"] + PAD)


def flat(rgba):
    return np.where(rgba[..., 3:] > 127, rgba[..., :3], BACK)


def vote(a, w, h):
    """One colour for each cell of a w x h grid: the sample in the middle of it that is closest to the others."""
    g = np.linspace(0.3, 0.7, 4)
    px, py = (((np.arange(n)[:, None] + g) * a.shape[1 - i] / n).astype(int) for i, n in enumerate((w, h)))
    q = a[py[:, None, :, None], px[None, :, None, :]].reshape(h, w, 16, 3).astype("int16")
    d = np.stack([np.abs(q - q[:, :, k : k + 1]).sum((2, 3)) for k in range(16)], 2)
    return np.take_along_axis(q, d.argmin(2)[..., None, None], 2)[:, :, 0]


def key_poses():
    """[(move, frame, small canvas, fine canvas)] for each group."""
    out = {}
    for sheet, m in KEYS.items():
        p = NB / f"{sheet}_out.png"
        if not p.exists():
            print("missing", p.name)
            continue
        fine = vote(np.asarray(Image.open(p).convert("RGB")), m["W"] * 2, m["H"] * 2)
        mag = np.minimum(fine[..., 0], fine[..., 2]) - fine[..., 1]
        rgba = np.dstack([fine.clip(0, 255).astype("uint8"), np.where(mag > 70, 0, 255).astype("uint8")])
        # Magenta that leaked into the edge goes back to the outline's own brown.
        leak = (rgba[..., 3] > 0) & (mag > 22)
        rgba[leak, 2] = np.minimum(rgba[leak, 2], (rgba[leak, 1].astype(int) + 4).clip(0, 255))
        for k, i, x, y, w, h in m["meta"]:
            e = 4
            c = rgba[(y - e) * 2 : (y + h + e) * 2, (x - e) * 2 : (x + w + e) * 2].copy()
            lab, n = nd.label(c[..., 3] > 0, np.ones((3, 3)))
            if n > 1:
                c[lab != 1 + np.bincount(lab.ravel())[1:].argmax()] = 0
            out.setdefault(GROUPS[k], []).append((k, i, on_canvas(k, i), place(c, ATLAS[k]["x"] + PAD - e, ATLAS[k]["y"] + PAD - e, 2)))
    return out


DIS = cv2.DISOpticalFlow_create(cv2.DISOPTICAL_FLOW_PRESET_MEDIUM)
DIS.setFinestScale(0)
DIS.setPatchSize(8)
DIS.setPatchStride(3)
DIS.setVariationalRefinementAlpha(40)
BY, BX = np.mgrid[0 : H * 2, 0 : W * 2]


def soft(c, z=4):
    g = cv2.resize(flat(c), None, fx=z, fy=z, interpolation=cv2.INTER_CUBIC)
    return cv2.GaussianBlur(g, (0, 0), z * 0.45)


def grey(c):
    f = cv2.cvtColor(c, cv2.COLOR_RGB2LAB)
    return cv2.addWeighted(f[..., 0], 0.8, f[..., 1], 0.6, -40)


def follow(t, k):
    """Where each fine pixel of frame t comes from in key k, in whole fine pixels, and how well it fits."""
    a, b = soft(t), soft(k)
    f = DIS.calc(grey(a), grey(b), None)
    f = f[1::2, 1::2] / 2.0  # 4x to 2x
    f = np.stack([nd.median_filter(f[..., n], 9) for n in (0, 1)], -1)
    d = np.round(f).astype(int)
    y, x = (BY + d[..., 1]).clip(0, H * 2 - 1), (BX + d[..., 0]).clip(0, W * 2 - 1)
    a2, b2 = a[1::2, 1::2].astype(int), b[1::2, 1::2].astype(int)
    cost = cv2.blur(np.abs(a2 - b2[y, x]).sum(-1).astype("float32"), (5, 5))
    return y, x, cost


def epx(a, tol=14):
    """Scale2x with a tolerance: every diagonal step becomes two half steps, and nothing else moves."""
    lab = cv2.cvtColor(a[..., :3].copy(), cv2.COLOR_RGB2LAB).astype(int)
    lab = lab if a.shape[2] == 3 else np.dstack([lab, a[..., 3:].astype(int)])
    p, q = (np.pad(z, ((1, 1), (1, 1), (0, 0)), "edge") for z in (a, lab))
    at = lambda z, d: z[1 + d[0] : z.shape[0] - 1 + d[0], 1 + d[1] : z.shape[1] - 1 + d[1]]
    far = lambda u, v: np.abs(u - v).sum(-1) > tol
    up, right, left, down = (-1, 0), (0, 1), (0, -1), (1, 0)
    out = np.repeat(np.repeat(a, 2, 0), 2, 1)
    for y, x, u, v, uo, vo in ((0, 0, left, up, right, down), (0, 1, up, right, down, left), (1, 0, down, left, up, right), (1, 1, right, down, left, up)):
        U, V = at(q, u), at(q, v)
        m = ~far(U, V) & far(U, at(q, uo)) & far(V, at(q, vo)) & far(lab, U)
        out[y::2, x::2][m] = at(p, u)[m]
    return out


def sharpen(t, keys, give_up=48):
    far = [np.abs(flat(t).astype(int) - flat(k[2])).sum() for k in keys]
    best = None
    for n in np.argsort(far)[:4]:
        y, x, cost = follow(t, keys[n][2])
        got, cost = keys[n][3][y, x], cost * (1 + 0.04 * list(np.argsort(far)).index(n))
        if best is None:
            best, pix = cost, got
        else:
            win = nd.median_filter((cost + 10 < best).astype("uint8"), 7) > 0
            best, pix = np.where(win, cost, best), np.where(win[..., None], got, pix)
    # A paw in full swing, a tail no key pose has: there the original's own pixels are doubled instead.
    a, b = cv2.resize(flat(pix), (W, H), interpolation=cv2.INTER_AREA).astype(int), flat(t).astype(int)
    off = cv2.blur(np.abs(a - b).sum(-1).astype("float32"), (5, 5)) > give_up * 1.6
    off = np.kron(nd.binary_dilation(nd.binary_opening(off, np.ones((2, 2))), iterations=2), np.ones((2, 2))) > 0
    return np.where(off[..., None], epx(t), pix), best


def tidy(a):
    """Closes pinholes and drops crumbs left along seams."""
    m = a[..., 3] > 127
    lab, n = nd.label(m, np.ones((3, 3)))
    if n > 1:
        m = lab == 1 + np.bincount(lab.ravel())[1:].argmax()
    hole = nd.binary_fill_holes(m) & ~m
    lab, n = nd.label(hole)
    small = np.isin(lab, 1 + np.nonzero(np.bincount(lab.ravel(), minlength=n + 1)[1:] < 14)[0]) if n else hole
    i = nd.distance_transform_edt(~m, return_distances=False, return_indices=True)
    out = np.where(small[..., None], a[i[0], i[1]], a)
    m = m | small
    # A pixel that sticks out alone, or a notch one pixel wide, is a seam and not drawing.
    nb = nd.convolve(m.astype(int), np.array([[0, 1, 0], [1, 0, 1], [0, 1, 0]]), mode="constant")
    m2 = (m & (nb > 1)) | (~m & (nb > 2))
    out = np.where((m2 & ~m)[..., None], a[i[0], i[1]], out)
    out[..., 3] = m2 * 255
    out[~m2] = 0
    return out


def palette(keys, n=64):
    """The colours all redrawn poses share."""
    px = np.concatenate([k[3][k[3][..., 3] > 0][:, :3] for g in keys.values() for k in g])
    lab = cv2.cvtColor(px[None], cv2.COLOR_RGB2LAB)[0].astype("float32")
    cv2.setRNGSeed(7)
    lab = lab[np.random.default_rng(7).permutation(len(lab))[:60000]]
    _, _, c = cv2.kmeans(lab, n, None, (3, 60, 0.2), 3, cv2.KMEANS_PP_CENTERS)
    return c


def paint(a, pal):
    """The nearest shared colour, and a speck alone in a flat area takes the colour around it."""
    lab = cv2.cvtColor(a[..., :3].copy(), cv2.COLOR_RGB2LAB).astype("float32")
    i = np.stack([((lab - c) ** 2).sum(-1) for c in pal], -1).argmin(-1)
    return np.where(a[..., 3] > 0, i, -1)


def still(a, b):
    """Where two original frames are the same drawing."""
    d = np.abs(flat(a).astype(int) - flat(b).astype(int)).sum(-1)
    return np.kron(nd.maximum_filter(d, 3) < 36, np.ones((2, 2))) > 0


def build(move, keys, pal):
    m, old = ATLAS[move], [on_canvas(move, i) for i in range(ATLAS[move]["frames"])]
    new = [paint(tidy(sharpen(t, keys[GROUPS[move]], 120 if move == "work" else 48)[0]), pal) for t in old]
    # Nothing shimmers: what stood still in the original film keeps the very same pixels.
    order = list(range(len(old)))
    for t in (order if m.get("loop", True) else []) + order:
        if t or m.get("loop", True):
            new[t] = np.where(still(old[t], old[t - 1]), new[t - 1], new[t])
    return new


def pack(frames, pal):
    rgb = np.vstack([cv2.cvtColor(pal.round().clip(0, 255).astype("uint8")[None], cv2.COLOR_LAB2RGB)[0], np.zeros((1, 3), "uint8")])
    im = Image.fromarray(np.where(np.hstack(frames) < 0, len(pal), np.hstack(frames)).astype("uint8"), "P")
    im.putpalette(rgb.tobytes())
    im.info["transparency"] = len(pal)
    return im


def head(m, f):
    """The middle of the head: where a move stands, whichever way the tail points."""
    x = np.nonzero((f[: int(len(f) * 0.3), :, 3] > 127).any(0))[0]
    return (x[0] + x[-1] + 1) / 2


def clean(name, im):
    """The video left a white smear next to the laptop, behind the typing hand. It takes the colours around it."""
    if name != "work": return im
    rgba, k = np.array(im.convert("RGBA")), im.height / 156
    ix = np.array(im) if im.mode == "P" else rgba.copy().view(np.uint32)[..., 0]
    rgba = rgba.astype(int)
    w = im.width // ATLAS[name]["frames"]
    for i in range(ATLAS[name]["frames"]):
        box = np.s_[int(88 * k) : int(114 * k), i * w + int(54 * k) : i * w + int(80 * k)]
        f, c = ix[box], rgba[box]
        bad = (np.ptp(c[..., :3], -1) < 26) & (c[..., :3].min(-1) > 84) & (c[..., 3] > 0)
        while bad.any():
            was = bad.copy()
            for y, x in zip(*np.nonzero(was)):
                near = [int(f[v, u]) for v in range(max(0, y - 1), min(len(f), y + 2)) for u in range(max(0, x - 1), min(f.shape[1], x + 2)) if not was[v, u]]
                if near: f[y, x], bad[y, x] = max(sorted(set(near)), key=near.count), False
            if (was == bad).all(): break
    if im.mode != "P": return Image.fromarray(ix[..., None].view(np.uint8).copy())
    out = Image.fromarray(ix, "P")
    out.putpalette(im.getpalette())
    out.info = im.info
    return out


def others(atlas):
    """The original sheets serve as the middle size, and the sheets drawn for very small places stay as they were."""
    small = json.loads((SRC / "small.json").read_text())
    # The headphones were filmed apart. This is how far their canvas is from the standing one.
    a, b = ATLAS["idle"], ATLAS["phones"]
    dx = a["x"] + head(a, frame("idle", 0)) - b["x"] - head(b, frame("phones", 0))
    dy = a["y"] + a["height"] - b["y"] - b["height"]
    for k, m in ATLAS.items():
        ox, oy = (dx, dy) if GROUPS[k] == "music" else (0, 0)
        atlas[k]["x"] += round(ox * 2)
        atlas[k]["y"] += round(oy * 2)
        stand = {"body": ("idle", a["x"]), "music": ("phones", b["x"])}.get(GROUPS[k])
        mid = m["x"] + m["width"] / 2 - stand[1] - head(None, frame(stand[0], 0)) if stand else m["width"] / 2 - head(None, frame(k, 0)) if k in ("work", "nap") else 0
        atlas[k]["mid"] = atlas[k]["x"] + atlas[k]["width"] / 2 - 2 * (m["x"] + ox + m["width"] / 2) + mid * 2
        atlas[k + "_m"] = {**m, "file": f"{k}_m.png", "x": round(m["x"] + ox), "y": round(m["y"] + oy), "mid": mid}
        atlas[k + "_s"] = {**small[k], "file": f"{k}_s.png", "mid": mid * small[k]["height"] / m["height"]}
        for z, p in (("_m", SRC / m["file"]), ("_s", SRC / f"{k}_s.png")):
            (clean(k, Image.open(p)) if z == "_m" else Image.open(p)).save(OUT / f"{k}{z}.png", optimize=True)


def main(moves):
    keys = key_poses()
    pal = palette(keys)
    atlas = json.loads((OUT / "atlas.json").read_text()) if moves else {}
    for k in moves or ATLAS:
        fr = np.stack(build(k, keys, pal))
        y, x = (np.nonzero((fr >= 0).any((0, n)))[0] for n in (2, 1))
        x0, x1, y0, y1 = x[0] & ~1, x[-1] + 1 + (x[-1] + 1 & 1), y[0] & ~1, y[-1] + 1 + (y[-1] + 1 & 1)
        clean(k, pack([f[y0:y1, x0:x1] for f in fr], pal)).save(OUT / f"{k}.png", optimize=True, transparency=len(pal))
        atlas[k] = {**ATLAS[k], "file": f"{k}.png", "width": int(x1 - x0), "height": int(y1 - y0), "x": int(x0 - PAD * 2), "y": int(y0 - PAD * 2)}
        print(k, atlas[k]["width"], atlas[k]["height"], len(fr), (OUT / f"{k}.png").stat().st_size // 1024, "KB", flush=True)
    if not moves:
        others(atlas)
    (OUT / "atlas.json").write_text(json.dumps(atlas, indent=1))


if __name__ == "__main__":
    main(sys.argv[1:])
