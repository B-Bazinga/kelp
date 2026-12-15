"""Paints out the orange fish in the cove so animated fish can swim there instead.  python clear_fish.py IN OUT
Each fish is covered by a whole patch of nearby water at the same depth, chosen where the edges match best."""
import sys
import numpy as np
from PIL import Image
a = np.asarray(Image.open(sys.argv[1]).convert("RGB")).astype(int).copy(); h, w, _ = a.shape
r, g, b = a[..., 0], a[..., 1], a[..., 2]
hot = (r > 120) & (r > g * 1.9) & (r > b * 1.7); hot[:160] = False
left = hot.copy(); n = 0
while left.any():
    y, x = np.argwhere(left)[0]; y0, y1, x0, x1 = y, y + 1, x, x + 1
    while True:  # grow the box until no fish pixel is within three pixels of it
        ys, xs = np.nonzero(hot[max(0, y0 - 3):y1 + 3, max(0, x0 - 3):x1 + 3]); ys += max(0, y0 - 3); xs += max(0, x0 - 3)
        box = (min(y0, ys.min()), max(y1, ys.max() + 1), min(x0, xs.min()), max(x1, xs.max() + 1))
        if box == (y0, y1, x0, x1): break
        y0, y1, x0, x1 = box
    left[y0:y1, x0:x1] = False
    Y0, Y1, X0, X1 = max(0, y0 - 3), min(h, y1 + 3), max(0, x0 - 4), min(w, x1 + 4); best = None
    for dy in range(-6, 7):
        for dx in range(-90, 91):
            if abs(dx) < X1 - X0 and abs(dy) < Y1 - Y0: continue
            if X0 + dx < 0 or X1 + dx > w or Y0 + dy < 160 or Y1 + dy > h: continue
            if hot[Y0 + dy:Y1 + dy, X0 + dx:X1 + dx].any(): continue
            p, q = a[Y0 + dy:Y1 + dy, X0 + dx:X1 + dx], a[Y0:Y1, X0:X1]
            cost = sum(np.abs(p[s] - q[s]).sum() for s in (np.s_[0], np.s_[-1], np.s_[:, 0], np.s_[:, -1]))
            if best is None or cost < best[0]: best = (cost, p.copy())
    a[Y0:Y1, X0:X1] = best[1]; n += 1
Image.fromarray(a.astype("uint8")).save(sys.argv[2], optimize=True); print(n, "fish covered")
