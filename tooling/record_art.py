"""Draws the record: black vinyl with real groove spacing, track gaps and light that stays put while the disc turns.
    python tooling/record_art.py
Writes assets/record/disc.png (turns) and assets/record/light.png (stays still, added on top)."""
from pathlib import Path
import numpy as np
from PIL import Image
N, SS = 640, 2
OUT = Path(__file__).resolve().parent.parent / "assets/record"; OUT.mkdir(exist_ok=True)
n = N * SS
y, x = (np.mgrid[:n, :n] + 0.5) / n * 2 - 1
r, th = np.hypot(x, y), np.arctan2(y, x)
rng = np.random.default_rng(11)
edge = np.clip((0.996 - r) * n / 2, 0, 1)
# grooves: fine rings whose depth wanders the way loud and quiet passages do
k = np.arange(4000) / 4000
loud = np.interp(r, k, np.convolve(rng.random(4000), np.ones(60) / 60, "same"))
fine = np.sin(r * 2 * np.pi * 118 + 0.5 * np.sin(th * 3 + r * 40)) * 0.5 + 0.5
gap = np.ones_like(r)
for g in (0.50, 0.61, 0.735, 0.87):
    gap *= 1 - 0.85 * np.exp(-(((r - g) / 0.0045) ** 2))
groove = (r > 0.40) & (r < 0.955)
v = np.where(groove, 17 + 13 * fine * (0.35 + 1.3 * loud) * gap, 19.0)
v += 16 * np.exp(-(((r - 0.972) / 0.010) ** 2)) + 8 * np.exp(-(((r - 0.958) / 0.003) ** 2))  # the raised rim
v += rng.normal(0, 0.8, r.shape)
disc = np.dstack([v * 0.93, v * 0.99, v * 0.97, edge * 255]).clip(0, 255).astype("uint8")
Image.fromarray(disc).resize((N, N), Image.Resampling.LANCZOS).save(OUT / "disc.png", optimize=True)
# light: two narrow opposite fans, as a lamp makes on real grooves, plus a soft window
def fan(a, w, p):
    d = np.abs((th - a + np.pi / 2) % np.pi - np.pi / 2)
    return np.exp(-((d / w) ** p))
l = 0.50 * fan(-0.95, 0.20, 1.35) + 0.20 * fan(-0.62, 0.10, 1.6) + 0.16 * fan(0.75, 0.16, 1.4)
l *= np.where(groove, 0.55 + 0.45 * fine * gap, 0.30) * np.clip((r - 0.36) / 0.2, 0, 1) ** 0.6
l += 0.22 * np.exp(-(((r - 0.975) / 0.008) ** 2)) * (0.25 + fan(-0.9, 0.6, 2))
a = (l * edge * 255).clip(0, 255)
tint = np.array([226, 240, 232])
light = np.dstack([np.full_like(r, t) for t in tint] + [a]).astype("uint8")
Image.fromarray(light).resize((N, N), Image.Resampling.LANCZOS).save(OUT / "light.png", optimize=True)
