"""Paints the four scenes behind the music, as pixel art on the same grid as Pebble.

    python tooling/stage_art.py      writes assets/stage/*.png

One pixel here is one of Pebble's pixels, 0.8 units, so a panel of 680 by 236 is 850 by 295. The top stays dark for the
tabs, the middle calm for the words, and the detail gathers at the bottom, where Pebble stands on solid ground.
Pixels that may move (sky, water) carry an alpha of 254, 253 for water. crates/kelp-ui/src/stage.rs moves them.
"""
import math
from pathlib import Path
import numpy as np
from PIL import Image
OUT = Path(__file__).resolve().parent.parent / "assets/stage"; OUT.mkdir(exist_ok=True)
W, H = 850, 295; Y, X = np.mgrid[0:H, 0:W]
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 + 1 / 32; B = np.tile(BAYER, (H // 4 + 1, W // 4 + 1))[:H, :W]
h = lambda s: np.array([int(s[i:i + 2], 16) for i in (1, 3, 5)], float)
SKY, SEA = 254, 253

class Art:
    def __init__(s): s.c = np.zeros((H, W, 3)); s.a = np.full((H, W), SKY, np.uint8)
    def put(s, m, c, a=255): s.c[m] = h(c); s.a[m] = a
    def ramp(s, m, v, cols, a=None):
        """Colours in steps, mixed with an ordered dither where one turns into the next. v runs from 0 to 1."""
        n = len(cols) - 1; u = np.clip(v, 0, 1) * n; i = np.minimum(u.astype(int), n - 1); f = u - i; up = np.clip((f - 0.5) * 2.2 + 0.5, 0, 1) > B; k = i + up; C = np.array([h(c) for c in cols]); s.c[m] = C[k][m]
        if a is not None: s.a[m] = a
    def save(s, name):
        px = np.dstack([s.c.astype(np.uint8), s.a]); flat = px.reshape(-1, 4); cols, at = np.unique(flat, axis=0, return_inverse=True); assert len(cols) <= 256, len(cols)
        im = Image.fromarray(at.reshape(H, W).astype(np.uint8), "P"); im.putpalette(cols[:, :3].flatten().tolist()); im.save(OUT / f"{name}.png", optimize=True, transparency=bytes(cols[:, 3].tolist())); Image.fromarray(px[..., :3]).save(OUT.parent / "stage" / f"_{name}.png") if LOOK else None
LOOK = False

def ridge(seed, amp, base, rough=0.55, start=3, octaves=6):
    r = np.random.default_rng(seed); x = np.arange(W); y = np.zeros(W); a = 1.0; n = start
    for _ in range(octaves): p = r.uniform(-1, 1, n + 2); u = x / W * n; i = u.astype(int); f = u - i; y += a * (p[i] * (1 - f) + p[i + 1] * f); a *= rough; n *= 2
    return np.round(base - y * amp).astype(int)
def blobs(seed, n, x0, x1, y0, y1, r0, r1):
    r = np.random.default_rng(seed); m = np.zeros((H, W), bool)
    for _ in range(n): cx, cy, q = r.uniform(x0, x1), r.uniform(y0, y1), r.uniform(r0, r1); m |= (X - cx) ** 2 + ((Y - cy) * 1.15) ** 2 < q * q
    return m
def edge_up(m): o = m.copy(); o[1:] &= ~m[:-1]; return o
def shore(top, seed): """The ground Pebble stands on: high at the right, running out towards the middle."""; n = ridge(seed, 3, 0, octaves=7, start=9); return (np.interp(np.arange(W), [0, 120, 330, 470, 600, 690, 850], [284, 289, 300, 300, 292, top, top - 2]) + n * 0.8).round().astype(int)
def grass(a, top, cols, seed, lo, hi, tall=15, dense=0.6):
    r = np.random.default_rng(seed)
    for x in range(lo, hi):
        if r.random() > dense: continue
        t = int(r.uniform(0.3, 1) ** 2 * tall) + 2; lean = r.uniform(-0.45, 0.45); c = h(cols[r.integers(len(cols))])
        for k in range(t):
            u, y = int(round(x + lean * k * k / max(t, 1) * 1.4)), top[x] - k
            if 0 <= u < W and 0 <= y < H: a.c[y, u] = c; a.a[y, u] = 255
def pine(a, x, y, t, dark, light):
    for k in range(t):
        w = int((k % 7) * 0.45 + k * 0.26); yy = y - t + k
        if 0 <= yy < H: l, r_ = max(0, x - w), min(W, x + w + 1); a.c[yy, l:r_] = h(dark); a.a[yy, l:r_] = 255; a.c[yy, l:max(l, min(r_, x - w // 3))] = h(light) if k % 7 > 3 else h(dark)

def sunset():
    a = Art(); line = 222; a.ramp(Y < line, (Y - 34) / (line - 34), ["#060c0f", "#0c1220", "#171a33", "#2a2045", "#452852", "#69325a", "#8e3f58", "#b1534f", "#cf6d48", "#e58a4a"], SKY)
    sx, sy, sr = 684, 200, 31; d = np.hypot(X - sx, Y - sy); sky = Y < line
    for q, c in ((54, "#a14a55"), (43, "#c9624d")): a.put(sky & (d < q) & (np.clip((q - d) / 16, 0, 1) > B) & (a.c.sum(2) < h(c).sum()), c, SKY)
    sun = sky & (d < sr); a.ramp(sun, (Y - (sy - sr)) / (2 * sr), ["#ffe9ae", "#ffd98c", "#ffbf68", "#ff9d55", "#f57c4d"], 255)
    for k, (y, t) in enumerate(((196, 1), (203, 2), (210, 3), (217, 4))): a.put(sun & (Y >= y) & (Y < y + t), "#b1534f" if k < 2 else "#cf6d48")
    # Long thin clouds, lit from below.
    r = np.random.default_rng(4)
    for cx, cy, w, t in ((96, 120, 120, 8), (250, 152, 150, 7), (470, 136, 120, 6), (742, 128, 130, 9), (380, 176, 110, 5), (690, 168, 90, 5), (60, 178, 110, 6)):
        n = np.interp(np.arange(W), np.linspace(cx - w, cx + w, 22), r.uniform(0.35, 1, 22)); s = t * np.sqrt(np.clip(1 - ((np.arange(W) - cx) / w) ** 2, 0, 1)) * n; m = (Y > cy - s) & (Y < cy + s * 0.45); low = m & (Y > cy - s * 0.15); v = (cy - 110) / 80; a.put(m, "#3a2450" if v < .35 else "#5c2d57"); a.put(low, "#84395a" if v < .35 else "#b7544f"); a.put(m & (Y >= cy + s * 0.45 - 1.4), "#c76350" if v < .35 else "#f09a58")
    # The sea, with the sky upside down in it.
    m = Y >= line; a.ramp(m, (Y - line) / (H - line), ["#a64c50", "#7d3a55", "#572c52", "#3a2248", "#26193a", "#17132b"], SEA)
    for y in range(line + 1, H):
        u = (y - line) / (H - line); n = int(5 + 8 * (1 - u))
        for _ in range(n): x = int(r.uniform(0, W)); w = int(r.uniform(6, 26) * (0.5 + u)); a.c[y, x:x + w] = h("#c9634e" if u < .22 and r.random() < .5 else "#8e4057" if u < .5 else "#4c2a52")
        half = int(sr * (0.95 - 0.35 * u) * r.uniform(0.35, 1)); 
        if r.random() < 0.82 - u * 0.4: o = int(r.uniform(-9, 9) * (0.4 + u)); a.c[y, max(0, sx + o - half):sx + o + half] = h(["#ffd98c", "#ffb260", "#ef8650"][min(2, int(u * 3 + r.random()))])
    # Headlands.
    for seed, amp, base, lo, hi, c, l in ((11, 24, 208, 0, 330, "#4b2850", "#65325a"), (5, 30, 214, 700, 850, "#4b2850", "#65325a"), (21, 22, 219, 0, 190, "#2c1b3a", "#4b2850")):
        t = ridge(seed, amp, base); fade = np.interp(np.arange(W), [lo - 1, lo, hi - 90, hi] if lo == 0 else [lo, lo + 70, hi, hi + 1], [0, 0, 0, 40] if lo == 0 else [40, 0, 0, 0]); t = np.maximum(t + fade.astype(int), 150); m = (Y >= t) & (Y < line) & (X >= lo) & (X < hi); a.put(m, c); a.put(m & (Y < t + 2), l)
    g = shore(271, 8); m = Y >= g; a.ramp(m, (Y - g) / 26, ["#3d2440", "#261a33", "#171126"], 255); a.put(m & (Y < g + 1), "#b9604f"); a.put(m & (Y == g + 1), "#7b3d55"); grass(a, g, ["#2c1b3a", "#4a2a48", "#8a4650", "#c9774f"], 3, 655, 715, 18, 0.55); grass(a, g, ["#2c1b3a", "#4a2a48", "#8a4650"], 5, 806, 850, 24, 0.7); grass(a, g, ["#20152d", "#3a2240", "#6b3850"], 9, 0, 150, 17, 0.6); a.save("sunset")

def aurora():
    a = Art(); line = 226; a.ramp(Y < line, (Y - 30) / (line - 30), ["#050a0d", "#07111b", "#0a1a2a", "#0e2638", "#133446", "#1b4653"], SKY); r = np.random.default_rng(2)
    for _ in range(210): x, y = r.integers(0, W), int(r.uniform(0, 1) ** 1.3 * 190) + 6; a.c[y, x] = h(r.choice(["#3d6272", "#6f97a1", "#b9d8d6"], p=[.55, .33, .12]))
    for seed, amp, base, c, l, s in ((3, 46, 182, "#12303f", "#1c4555", "#3f7480"), (14, 40, 206, "#0c2330", "#153a48", "#5a98a0")):
        t = ridge(seed, amp, base, 0.52, 5); m = (Y >= t) & (Y < line); a.put(m, c); sl = np.gradient(t.astype(float)); sl = np.convolve(sl, np.ones(5) / 5, "same"); light = m & (np.tile(sl, (H, 1)) > 0.1); a.put(light & (((Y - t) < 46) & (np.clip(1 - (Y - t) / 46, 0, 1) > B * 0.9)), l); n = np.random.default_rng(seed).integers(0, 7, W); cap = m & (Y < np.minimum(t + 5 + n, 188 if seed == 3 else 196)); a.put(cap & ~light, l); a.put(cap & light, s)
    m = Y >= line; a.ramp(m, (Y - line) / (H - line), ["#1a4450", "#123340", "#0c2430", "#081821", "#060f16"], SEA)
    for y in range(line + 2, H, 2):
        for _ in range(7): x = int(r.uniform(0, W)); w = int(r.uniform(8, 44)); a.c[y, x:x + w] = h("#1f5560" if y < line + 22 else "#12333f")
    a.put((Y == line) | (Y == line + 1), "#2c6670", SEA)
    for x in range(0, W, 5):
        t = int(r.uniform(9, 26) * (0.5 + 0.5 * math.sin(x / 47 + 1.4) ** 2) + 4); pine(a, x + int(r.integers(-2, 3)), line + 1, t, "#071a1f", "#0e2f34")
    g = shore(270, 8); m = Y >= g; a.ramp(m, (Y - g) / 24, ["#cfe9e6", "#8fbcc0", "#4c7f89", "#21444f", "#122a33"], 255); a.put(m & (Y < g + 1), "#f4fffb")
    for x, t in ((838, 92), (812, 50), (14, 74), (44, 44), (682, 26)): pine(a, x, g[x] + 3, t, "#06171c", "#12383c"); 
    for x, t in ((838, 92), (812, 50), (14, 74), (44, 44)):
        for k in range(10, t, 7): y = g[x] + 3 - t + k + 3; w = int(k * 0.2); a.c[y, max(0, x - w - 1):min(W, x + 1)] = h("#a9d3d2")
    a.save("aurora")

def reef():
    a = Art(); a.ramp(Y >= 0, (Y - 26) / (H - 26), ["#050d10", "#07181d", "#0a262d", "#0d363d", "#11474c", "#16585a", "#1d6a66"], SKY); r = np.random.default_rng(6)
    for seed, amp, base, c, l in ((7, 34, 232, "#0e3f46", "#15525a"), (17, 30, 256, "#0a3038", "#114049")): t = ridge(seed, amp, base, 0.6, 5); t = t + np.interp(np.arange(W), [0, 200, 330, 560, 660, 850], [-26, 0, 22, 22, 0, -22]).astype(int); m = Y >= t; a.put(m, c); a.put(m & (Y < t + 2), l)
    g = shore(272, 8); g = np.minimum(g, 288); m = Y >= g; a.ramp(m, (Y - g) / 22, ["#d9bd86", "#a98f66", "#6b6650", "#38483f"], 255); a.put(m & (Y < g + 1), "#f5dfae"); a.put(m & (r.random((H, W)) < 0.035) & (Y > g + 2), "#8a7550")
    def fan(x, y, size, n, c, l, spread=1.5, seed=0):
        q = np.random.default_rng(seed)
        def go(x, y, ang, ln, w):
            for k in range(int(ln)):
                x += math.sin(ang); y -= math.cos(ang); ang += q.uniform(-0.05, 0.05); i, j = int(round(x)), int(round(y))
                if 0 <= j < H: a.c[j, max(0, i - w // 2):max(0, min(W, i - w // 2 + w))] = h(c); a.a[j, max(0, i - w // 2):max(0, min(W, i - w // 2 + w))] = 255; 0 <= i - w // 2 < W and a.c.__setitem__((j, i - w // 2), h(l))
            if ln > 5:
                for s in (-1, 1): go(x, y, ang + s * q.uniform(0.25, 0.55) * spread / 1.5, ln * q.uniform(0.62, 0.8), max(1, w - 1))
        for k in range(n): go(x + (k - n / 2) * 3, y, (k - (n - 1) / 2) * 0.35, size, 4)
    def dome(x, y, rx, ry, c, l, dk):
        m = ((X - x) / rx) ** 2 + ((Y - y) / ry) ** 2 < 1; m &= Y <= y; v = ((X - x) / rx * 0.6 + (Y - y) / ry + 1.1) ; a.put(m, c); a.put(m & (v < 0.42), l); a.put(m & (v > 1.05), dk); a.put(m & ((X + Y * 2 + (X // 5) * 3) % 7 == 0), dk)
    def weed(x, y, t, c, l):
        for k in range(t): i = int(round(x + math.sin(k * 0.16 + x) * 2.6)); j = y - k; w = 2 if k < t * .7 else 1; a.c[j, i:i + w] = h(c); a.c[j, i] = h(l); a.a[j, i:i + w] = 255; leaf = k % 6 < 3 and k < t - 3; s = 1 if k % 12 < 6 else -1; leaf and a.c.__setitem__((j, np.clip(np.arange(i + (w if s > 0 else -4), i + (w + 4 if s > 0 else 0)), 0, W - 1)), h(c)); leaf and a.a.__setitem__((j, np.clip(np.arange(i + (w if s > 0 else -4), i + (w + 4 if s > 0 else 0)), 0, W - 1)), 255)
    for x, t in ((820, 112), (836, 138), (845, 90), (12, 120), (27, 88), (4, 70), (690, 40)): weed(x, int(g[x]) + 2, t, "#1b5a45", "#2f7a52")
    fan(800, int(g[800]) + 1, 17, 3, "#b4545f", "#e8897d", seed=3); fan(56, int(g[56]) + 1, 19, 3, "#8a4a78", "#bd74a0", seed=8); fan(672, int(g[672]) + 1, 10, 3, "#c98038", "#f2b45c", seed=5); fan(112, int(g[112]) + 1, 11, 3, "#b4545f", "#e8897d", seed=12)
    dome(94, g[94] + 2, 17, 13, "#b98a3c", "#e9bd63", "#86602a"); dome(846, g[846] + 2, 22, 18, "#4f7f9a", "#86b9c6", "#335a74"); dome(148, g[148] + 2, 11, 8, "#4f7f9a", "#86b9c6", "#335a74"); a.save("reef")

def rain():
    a = Art(); line = 240; a.ramp(Y < line, (Y - 30) / (line - 30), ["#060a0e", "#0a1019", "#101826", "#182333", "#223142", "#2f4152"], SKY); r = np.random.default_rng(12)
    for k, (c, l, lo, hi, w0, w1, lit) in enumerate((("#1b2737", "#233245", 60, 112, 22, 46, .10), ("#121c2a", "#1a2738", 34, 84, 26, 54, .22))):
        x = -8
        while x < W:
            w = int(r.integers(w0, w1)); t = int(r.uniform(lo, hi) * (0.62 if 300 < x < 560 else 1)); top = line - t; m = (X >= x) & (X < x + w) & (Y >= top) & (Y < line); a.put(m, c); a.put(m & (Y == top), l); a.put(m & (X == x), l)
            if r.random() < .5: q = int(w * .25); a.put((X >= x + q) & (X < x + w - q) & (Y >= top - 7) & (Y < top), c); a.put((X == x + w // 2) & (Y >= top - 20) & (Y < top - 7), c)
            step = 6 if k else 5
            for yy in range(top + 5, line - 4, step + 1):
                for xx in range(x + 4, x + w - 4, step):
                    if r.random() < lit: cc = r.choice(["#f2b45c", "#ffd98c", "#d98a4a", "#7fb6c4"], p=[.45, .25, .2, .1]) if k else r.choice(["#8a6a4a", "#6b7f86"]); a.c[yy:yy + 3, xx:xx + 2] = h(cc)
            x += w + int(r.integers(-3, 7))
    # The harbour: wet, and full of the windows above it.
    m = Y >= line; a.ramp(m, (Y - line) / (H - line), ["#1d2c3b", "#15212e", "#0e1721", "#0a1018"], SEA)
    for y in range(line + 1, H):
        src = np.clip(line - int((y - line) * 1.7) - 4, 0, H - 1); row = a.c[src]; lit = row.sum(1) > 330; s = int(r.integers(-2, 3)); lit = np.roll(lit, s); lit &= r.random(W) < 0.85 - (y - line) / 90; a.c[y, lit] = row[np.roll(np.arange(W), -s)][lit] * (0.62 - (y - line) / 190)
    a.c = np.round(a.c / 6) * 6
    g = np.full(W, 270); deck = (X >= 590) & (Y >= 270); a.ramp(deck, (Y - 270) / 26, ["#6a4c3c", "#4a362f", "#2c2324"], 255); a.put(deck & (Y == 270), "#a87a56"); a.put(deck & (Y == 271), "#85603f"); a.put(deck & (Y > 271) & ((X + (Y - 270) * 0) % 34 == 12), "#221b1d"); a.put(deck & (Y == 281), "#221b1d")
    for x in (604, 700, 832): p = (X >= x) & (X < x + 9) & (Y >= 250) & (Y < H); a.put(p, "#3a2c2a"); a.put(p & (X == x), "#75553f"); a.put(p & (Y < 252), "#a87a56")
    # A lamp, and the light it drops.
    lx = 800; a.put((X >= lx) & (X < lx + 3) & (Y > 168) & (Y < 271), "#1a1f26"); a.put((X == lx) & (Y > 168) & (Y < 271), "#59606a"); a.put((X > lx - 24) & (X < lx + 3) & (Y >= 166) & (Y < 169), "#1a1f26"); a.put((np.abs(X - lx + 21) < 8 - (172 - Y).clip(0, 5)) & (Y >= 168) & (Y < 173), "#2b323b"); a.put((np.abs(X - lx + 21) < 5) & (Y >= 173) & (Y < 176), "#ffe9ae")
    cone = (Y >= 176) & (Y < 270) & (np.abs(X - lx + 21) < 5 + (Y - 176) * 0.42); a.c[cone & (a.a != 255) & (B < 0.36 - (Y - 176) / 420)] = h("#5a4c42"); a.put((Y == 270) & (np.abs(X - lx + 21) < 44), "#ffd98c"); a.put((Y == 271) & (np.abs(X - lx + 21) < 36), "#d9a05e"); a.save("rain")

if __name__ == "__main__":
    import sys; LOOK = len(sys.argv) > 1
    sunset(); aurora(); reef(); rain(); print({f.stem: f.stat().st_size // 1024 for f in OUT.glob("[a-z]*.png")})
