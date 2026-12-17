"""Repaints the spot where the generator stamps its sparkle on a 480x270 scene, from the pixels around it.
    python tooling/repaint.py assets/scenes/NAME.png ..."""
import sys
import numpy as np
from PIL import Image
for f in sys.argv[1:]:
    im = Image.open(f); a = np.asarray(im.convert("RGB")).copy(); rng = np.random.default_rng(5); src = a.copy()
    for y in range(240, 260):
        for x in range(450, 471):
            if abs(x - 460) + abs(y - 250) > 10: continue
            for _ in range(60): # a random pixel just outside, nearer ones more often
                t, r = rng.uniform(0, 6.283), 10 + rng.exponential(2.5); u, v = x + (np.cos(t) * r * 1.5), y + np.sin(t) * r * .6
                u, v = int(round(u)), int(round(v))
                if 0 <= u < 480 and 0 <= v < 270 and abs(u - 460) + abs(v - 250) > 11: a[y, x] = src[v, u]; break
    Image.fromarray(a).quantize(255, Image.Quantize.MAXCOVERAGE, kmeans=3, dither=Image.Dither.NONE).save(f, optimize=True); print(f)
