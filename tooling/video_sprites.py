"""Turns a short video of Pebble on plain magenta into a clean pixel sprite sheet.

    python tooling/video_sprites.py [name ...]      reads assets/raw/moves.json

Each move names a video, the size of one art pixel in it, and the part to cut:
    "swim": {"video": "swim.mp4", "cell": 9.53, "from": 0, "to": 240, "len": [40, 56], "step": 2}

Steps: one colour per art pixel (the middle of the cell votes, so blurred edges don't), magenta out, the
biggest shape stays, one palette for every frame of every move, small flicker held still, and the best
looping stretch found by comparing frames. `small` also writes a version at that height for the app.
"""

import json
import subprocess
import sys
import tempfile
from functools import lru_cache
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
RAW, OUT = ROOT / "assets/raw", ROOT / "assets/pebble"


@lru_cache(2)
def frames(video):
    with tempfile.TemporaryDirectory() as d:
        subprocess.run(["ffmpeg", "-v", "error", "-i", str(RAW / video), f"{d}/%04d.png"], check=True)
        return [np.asarray(Image.open(p).convert("RGB")) for p in sorted(Path(d).glob("*.png"))]


def magenta(a):
    a = a.astype(int)
    return np.minimum(a[..., 0], a[..., 2]) - a[..., 1]


def sample(a, cell, ox=0.0, oy=0.0):
    """One colour and one yes/no per cell, from the middle of it."""
    h, w = a.shape[:2]
    nx, ny = int((w - ox) / cell), int((h - oy) / cell)
    grid = np.linspace(0.22, 0.78, 5)
    ys = (oy + (np.arange(ny)[:, None] + grid) * cell).astype(int).clip(0, h - 1)
    xs = (ox + (np.arange(nx)[:, None] + grid) * cell).astype(int).clip(0, w - 1)
    p = a[ys[:, None, :, None], xs[None, :, None, :]].reshape(ny, nx, 25, 3).astype("int16")
    bg = np.minimum(p[..., 0], p[..., 2]) - p[..., 1] > 55
    solid = bg.sum(2) < 13
    # The vote, for solid cells only: the sample closest to all the other solid samples.
    q, b = p[solid], bg[solid]
    d = np.zeros((len(q), 25), "int32")
    for k in range(25):
        d[:, k] = np.where(b, 900, np.abs(q - q[:, k : k + 1]).sum(-1)).sum(1) + 90000 * b[:, k]
    c = np.zeros((ny, nx, 3), int)
    c[solid] = q[np.arange(len(q)), d.argmin(1)]
    return c, solid


def biggest(m):
    lab = np.zeros(m.shape, int)
    best, n = None, 0
    for y, x in zip(*np.nonzero(m)):
        if lab[y, x]:
            continue
        n += 1
        stack, cells = [(y, x)], []
        lab[y, x] = n
        while stack:
            cy, cx = stack.pop()
            cells.append((cy, cx))
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    yy, xx = cy + dy, cx + dx
                    if 0 <= yy < m.shape[0] and 0 <= xx < m.shape[1] and m[yy, xx] and not lab[yy, xx]:
                        lab[yy, xx] = n
                        stack.append((yy, xx))
        if best is None or len(cells) > best[1]:
            best = (n, len(cells))
    return lab == best[0]


def despill(c):
    """Takes the magenta tint out of edge pixels."""
    c = c.astype(int).copy()
    m = np.minimum(c[..., 0], c[..., 2]) - c[..., 1]
    k = m > 8
    c[..., 0] = np.where(k & (c[..., 0] > 90), c[..., 0] - m // 3, c[..., 0])
    c[..., 2] = np.where(k, c[..., 2] - m, c[..., 2])
    return c.clip(0, 255)


def loop(sig, lo, hi, first, last):
    """The stretch whose end flows best into its start, judged on three frames each side."""
    v = sig.reshape(len(sig), -1).astype("float32")
    sq = (v * v).sum(1)
    e = (sq[:, None] + sq[None] - 2 * v @ v.T) / v.shape[1]
    best = None
    for i in range(first + 1, last - lo - 1):
        for n in range(lo, min(hi, last - i - 2) + 1):
            x = e[i - 1, i + n - 1] + e[i, i + n] + e[i + 1, i + n + 1]
            if best is None or x < best[0]:
                best = (x, i, n)
    return best


def palette(pixels, n):
    # Rare colours (the grey stone, the pink tongue) count for more than their share of pixels.
    _, inv, many = np.unique((pixels // 24).astype(int) @ [1, 16, 256], return_inverse=True, return_counts=True)
    chance = 1 / many[inv] ** 0.6
    sub = pixels[np.random.default_rng(7).choice(len(pixels), min(60000, len(pixels)), True, chance / chance.sum())].astype(float)
    im = Image.fromarray(sub.reshape(1, -1, 3).astype("uint8"))
    q = im.quantize(n, Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).convert("RGB")
    uniq = np.unique(np.asarray(q).reshape(-1, 3), axis=0).astype(float)
    for _ in range(12):
        near = ((sub[:, None] - uniq[None]) ** 2).sum(2).argmin(1)
        uniq = np.array([sub[near == i].mean(0) if (near == i).any() else uniq[i] for i in range(len(uniq))])
    return uniq.round()


def index(c, pal):
    return ((c[..., None, :].astype(float) - pal) ** 2).sum(-1).argmin(-1)


def calm(ix, m, pal, near=30):
    """A lone pixel in a close shade joins its neighbours: video noise, not drawing."""
    d = np.sqrt(((pal[:, None] - pal[None]) ** 2).sum(2))
    h, w = ix.shape
    pad = np.pad(np.where(m, ix, -1), 1, constant_values=-1)
    nb = np.stack([pad[1 + y : h + 1 + y, 1 + x : w + 1 + x] for y in (-1, 0, 1) for x in (-1, 0, 1) if x or y])
    count = np.stack([(nb == k).sum(0) for k in range(len(pal))])
    top, many = count.argmax(0), count.max(0)
    own = np.take_along_axis(count, ix[None], 0)[0]
    go = m & (own <= 1) & (many >= 4) & (d[ix, top] < near)
    return np.where(go, top, ix)


def settle(seq, masks, pal, near=24):
    """A pixel that only drifts to a neighbouring shade and back keeps its first shade."""
    d = np.sqrt(((pal[:, None] - pal[None]) ** 2).sum(2))
    out = [seq[0].copy()]
    for t in range(1, len(seq)):
        cur, prev = seq[t].copy(), out[-1]
        hold = masks[t] & masks[t - 1] & (d[cur, prev] < near)
        cur[hold] = prev[hold]
        out.append(cur)
    return out


def cut(name, m, pal, small=None):
    vid = frames(m["video"])
    cell = m["cell"] if not small else m["cell"] * m["tall"] / small
    step = m.get("step", 2)
    first, last = m.get("from", 0), min(m.get("to", len(vid)), len(vid))
    sig = np.stack([np.asarray(Image.fromarray(f).resize((160, 90), Image.Resampling.BOX)) for f in vid])
    if "len" in m:
        e, i, n = loop(sig, *m["len"], first, last)
        n = n // step * step
    else:
        e, i, n = 0, first, last - first
    seq = []
    for f in vid[i : i + n : step]:
        c, s = sample(f, cell, m.get("ox", 0) if not small else 0, m.get("oy", 0) if not small else 0)
        seq.append((despill(c), biggest(s)))
    box = np.any([s for _, s in seq], 0)
    ys, xs = np.nonzero(box.any(1))[0], np.nonzero(box.any(0))[0]
    y0, y1, x0, x1 = ys[0], ys[-1] + 1, xs[0], xs[-1] + 1
    seq = [(c[y0:y1, x0:x1], s[y0:y1, x0:x1]) for c, s in seq]
    if pal is None:
        return [c[s] for c, s in seq]
    masks = [s for _, s in seq]
    idx = settle([calm(index(c, pal), k, pal) for c, k in seq], masks, pal)
    h, w = masks[0].shape
    sheet = np.zeros((h, w * len(seq), 4), "uint8")
    for t, (ix, s) in enumerate(zip(idx, masks)):
        sheet[:, t * w : (t + 1) * w, :3] = pal[ix]
        sheet[:, t * w : (t + 1) * w, 3] = s * 255
    sheet[sheet[..., 3] == 0] = 0
    tag = f"{name}_s" if small else name
    OUT.mkdir(exist_ok=True)
    im = Image.fromarray(sheet)
    im.save(OUT / f"{tag}.png", optimize=True)
    size = (OUT / f"{tag}.png").stat().st_size
    print(f"{tag}: {len(seq)} frames of {w}x{h}, source {i}..{i + n}, loop error {e:.2f}, {size // 1024} KB")
    return {"file": f"{tag}.png", "frames": len(seq), "width": w, "height": h, "fps": 24 / step * m.get("rate", 1), "loop": m.get("loop", True), "x": int(x0), "y": int(y0)}


def main():
    moves = json.loads((RAW / "moves.json").read_text())
    want = sys.argv[1:] or list(moves)
    pal_file = RAW / "palette.json"
    if pal_file.exists() and sys.argv[1:]:
        pal = np.array(json.loads(pal_file.read_text()), float)
    else:
        pix = np.concatenate([np.concatenate(cut(n, {**moves[n], "step": 12}, None)) for n in moves if not moves[n].get("props")])
        pal = palette(pix, 48)
        pal_file.write_text(json.dumps(pal.astype(int).tolist()))
    atlas_file = OUT / "atlas.json"
    atlas = json.loads(atlas_file.read_text()) if atlas_file.exists() else {}
    for n in want:
        m = moves[n]
        p = pal
        if m.get("props"):
            p = palette(np.concatenate(cut(n, {**m, "step": 12}, None)), 40)
        atlas[n] = cut(n, m, p)
        if m.get("small"):
            m = {**m, "tall": atlas[n]["height"]}
            atlas[n + "_s"] = cut(n, m, p, m["small"])
    atlas_file.write_text(json.dumps(atlas, indent=2))


if __name__ == "__main__":
    main()
