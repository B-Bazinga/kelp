"""Reduces the painted kelp forest to its own 672x378 pixel grid.  python tooling/forest.py
The generator stamps a sparkle over a starfish at the bottom right; that spot is repainted with the rock beside it."""
from pathlib import Path
import numpy as np
from PIL import Image
ROOT = Path(__file__).resolve().parent.parent
a = np.asarray(Image.open(ROOT / "assets/raw/forest.png").convert("RGB"))
h, w = a.shape[0] // 4, a.shape[1] // 4
p = np.median(np.stack([a[y::4, x::4][:h, :w] for y in (1, 2) for x in (1, 2)]), 0).astype("uint8")
cx, cy, r = 644, 350, 15
yy, xx = np.mgrid[-r : r + 1, -r : r + 1]
src = p[cy - r : cy + r + 1, cx - 45 - r : cx - 45 + r + 1].copy()
d = np.abs(yy) + np.abs(xx) + np.random.default_rng(3).integers(0, 5, yy.shape)
dst = p[cy - r : cy + r + 1, cx - r : cx + r + 1]
dst[d < 19] = src[d < 19]
# A touch less blue, so this water belongs with the cove's.
f = p.astype(float)
f[..., 2] -= 0.55 * np.maximum(0, f[..., 2] - 0.80 * f[..., 1])
f[..., 1] += 2
im = Image.fromarray(f.clip(0, 255).astype("uint8"))
q = im.quantize(255, Image.Quantize.MAXCOVERAGE, kmeans=3, dither=Image.Dither.NONE)
q.save(ROOT / "assets/scenes/forest.png", optimize=True)
