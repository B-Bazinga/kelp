"""Doubles the pixels of the scenes.   python tooling/sharpen_scenes.py

Scenes: every diagonal step of the original drawing becomes two half steps (Scale2x with a tolerance), so each tree,
rock and leaf stays where it was. Above the waterline of the cove, Nano Banana 3 then refined the pines and rocks on
that finer grid (assets/raw/nb/cove_clear0/1_out.png). (opencv, numpy, Pillow, scipy)
"""

from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage as nd

from sharpen import epx, vote

A = Path(__file__).resolve().parent.parent / "assets"
rgb = lambda p: np.asarray(Image.open(A / p).convert("RGB"))


def save(a, name, colours=256):
    Image.fromarray(a).quantize(colours, Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).save(A / f"scenes/{name}.png", optimize=True)


def blend(a, b, y0, y1):
    """a above y0, b below y1, and the pixels of either in between, where they differ least."""
    d = np.abs(a[y0:y1].astype(int) - b[y0:y1]).sum(-1)
    cut = y0 + nd.uniform_filter1d(d.astype(float), 5, axis=1).argmin(0)
    return np.where((np.arange(len(a))[:, None] < cut)[..., None], a, b)


def scenes():
    for name, src in (("cove_clear", "raw/nb/cove_clear_out.png"), ("sea_floor", "scenes/sea_floor_source.png"), ("night_cove", "scenes/night_cove_source.png")):
        old = rgb(f"raw/scenes/{name}.png")
        a = vote(rgb(src), 480, 270).astype("uint8")
        a = np.where(np.abs(a.astype(int) - old).sum(-1, keepdims=True) > 90, old, a)  # what was painted out of the source stays out
        # Where the generator's mark was painted out, golden specks were left on the rock.
        box = a[236:264, 449:474]
        speck = nd.binary_dilation(box[..., 0].astype(int) - box[..., 2] > 12)
        i = nd.distance_transform_edt(speck, return_distances=False, return_indices=True)
        a[236:264, 449:474] = box[i[0], i[1]]
        b = epx(a)
        if name == "cove_clear":
            t = [vote(rgb(f"raw/nb/cove_clear{n}_out.png"), 512, 288).astype("uint8") for n in (0, 1)]
            top = b.copy()
            top[124:412, :512], top[124:412, 480:] = t[0], t[1][:, 32:]
            top[124:412, :480] = t[0][:, :480]
            top = blend(b, top, 126, 150)
            b = blend(top, b, 290, 312)
        save(b, name)
    Image.fromarray(epx(rgb("raw/scenes/cover_low_tide.png"))).save(A / "scenes/cover_low_tide.png", optimize=True)


if __name__ == "__main__":
    scenes()
