"""Cuts three still kelp plants out of assets/raw/kelp.mp4, tall for the site and short for the app.
They are bent row by row while drawing, so they can follow the music.  python tooling/kelp_plants.py"""
import json
import numpy as np
from PIL import Image
from video_sprites import OUT, calm, despill, frames, index, palette, sample, biggest
f = np.median(np.stack(frames("kelp.mp4")[:3]), 0).astype("uint8")
atlas = json.loads((OUT / "atlas.json").read_text())
for name, x0, x1 in (("a", 30, 208), ("b", 212, 390), ("c", 900, 1066)):
    for tag, cell in (("", 4.0), ("_s", 10.6)):
        c, s = sample(f[:, x0:x1], cell)
        s = biggest(s & (c[..., 2] <= c[..., 1] + 6)); c = despill(c)  # kelp is never bluer than it is green, the backdrop's edge is
        ys, xs = np.nonzero(s.any(1))[0], np.nonzero(s.any(0))[0]
        c, s = c[ys[0] : ys[-1] + 1, xs[0] : xs[-1] + 1], s[ys[0] : ys[-1] + 1, xs[0] : xs[-1] + 1]
        pal = palette(c[s], 14)
        ix = calm(index(c, pal), s, pal)
        im = np.dstack([pal[ix].astype("uint8"), s * np.uint8(255)]); im[~s] = 0
        n = f"kelp_{name}{tag}"
        Image.fromarray(im).save(OUT / f"{n}.png", optimize=True)
        atlas[n] = {"file": f"{n}.png", "frames": 1, "width": im.shape[1], "height": im.shape[0], "fps": 1, "loop": True}
        print(n, im.shape[1::-1])
(OUT / "atlas.json").write_text(json.dumps(atlas, indent=2))
