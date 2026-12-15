"""Cut a generated sprite sheet into clean, aligned, transparent pixel-art frames.

Usage:
  python slice_sprites.py SHEET.png --rows idle,walk,wave,sleep --cols 4 --out ../assets/mascot
  python slice_sprites.py SHEET.png --rows idle,walk --mirror walk:3,walk:4 --out ...
  python slice_sprites.py SHEET.png --rows sleep --reuse sleep:4=2 --out ...   (frame 4 repeats frame 2)

What it does
  1. Finds each sprite on the flat magenta background (connected regions, assigned to grid cells).
  2. Keys out the magenta, including the pink fringe left by image compression.
  3. Samples the art back down to its real pixel grid, so it scales cleanly with nearest-neighbour.
  4. Aligns the frames of a row on one baseline and writes a strip per animation plus atlas.json.
"""
import argparse, json, pathlib
import numpy as np
from PIL import Image


def key_mask(a):
    """True where a pixel belongs to the character. Magenta has high red and blue, low green."""
    r, g, b = (a[..., i].astype(int) for i in range(3))
    return ~((np.minimum(r, b) - g) > 45)


def pixel_size(a, mask):
    """Estimate how many image pixels make up one art pixel, from the spacing of colour edges."""
    d = np.abs(np.diff(a.astype(int), axis=1)).sum(2) > 90
    d &= mask[:, 1:] | mask[:, :-1]
    hist = d.sum(0).astype(float)
    best, score = 4.0, -1
    for p in np.arange(4.0, 24.0, 0.05):
        phase = np.exp(2j * np.pi * np.arange(len(hist)) / p)
        s = abs((hist * phase).sum()) / hist.sum()
        if s > score:
            best, score = p, s
    return best, score


def downsample(a, mask, px, height):
    """Nearest sample from the centre of each art pixel, using the median of its core."""
    h, w = mask.shape
    nh, nw = max(1, round(h / px)), max(1, round(w / px))
    out = np.zeros((nh, nw, 4), np.uint8)
    for y in range(nh):
        for x in range(nw):
            y0, y1 = int((y + .25) * h / nh), int((y + .75) * h / nh) + 1
            x0, x1 = int((x + .25) * w / nw), int((x + .75) * w / nw) + 1
            m = mask[y0:y1, x0:x1]
            if m.mean() >= .5:
                out[y, x, :3] = np.median(a[y0:y1, x0:x1][m], axis=0)
                out[y, x, 3] = 255
    return out


def limit_colors(frames, n):
    """Flatten compression noise: every frame of an animation shares one small palette."""
    solid = np.concatenate([f[f[..., 3] > 0][:, :3] for f in frames])
    palette = Image.fromarray(solid[None]).quantize(n, method=Image.Quantize.MEDIANCUT, kmeans=4)
    done = []
    for f in frames:
        rgb = Image.fromarray(f[..., :3]).quantize(palette=palette, dither=Image.Dither.NONE).convert("RGB")
        done.append(np.dstack([np.array(rgb) * (f[..., 3:] > 0), f[..., 3]]))
    return done


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("sheet"); ap.add_argument("--rows", required=True)
    ap.add_argument("--cols", type=int, default=4); ap.add_argument("--px", type=float)
    ap.add_argument("--mirror", default=""); ap.add_argument("--out", required=True)
    ap.add_argument("--fps", default=""); ap.add_argument("--reuse", default="")
    ap.add_argument("--colors", type=int, default=40)
    o = ap.parse_args()
    rows = o.rows.split(",")
    mirror = {tuple(m.split(":")) for m in o.mirror.split(",") if m}
    reuse = {(n, int(d)): int(s) for n, d, s in (r.replace("=", ":").split(":") for r in o.reuse.split(",") if r)}
    fps = dict(f.split(":") for f in o.fps.split(",") if f)
    a = np.array(Image.open(o.sheet).convert("RGB")); mask = key_mask(a)
    px = o.px
    if not px:
        px, score = pixel_size(a, mask); print(f"art pixel = {px:.2f}px (confidence {score:.2f})")
    H, W = mask.shape; ch, cw = H / len(rows), W / o.cols
    out = pathlib.Path(o.out); (out / "frames").mkdir(parents=True, exist_ok=True)
    atlas_path = out / "atlas.json"
    atlas = json.loads(atlas_path.read_text()) if atlas_path.exists() else {}
    for r, name in enumerate(rows):
        frames = []
        for c in range(o.cols):
            y0, y1, x0, x1 = int(r * ch), int((r + 1) * ch), int(c * cw), int((c + 1) * cw)
            m = mask[y0:y1, x0:x1]
            ys = np.where(m.sum(1) > 3)[0]; xs = np.where(m.sum(0) > 3)[0]
            t, b, l, rr = ys[0], ys[-1] + 1, xs[0], xs[-1] + 1
            f = downsample(a[y0 + t:y0 + b, x0 + l:x0 + rr], m[t:b, l:rr], px, None)
            # keep where the sprite sat in its cell, so bobbing and jumping survive
            ox, oy = l / px - cw / px / 2, b / px
            if (name, str(c + 1)) in mirror:
                f = f[:, ::-1]; ox = -(ox + f.shape[1])
            frames.append((f, ox, oy))
        for (n, dst), src in reuse.items():
            if n == name:
                frames[dst - 1] = frames[src - 1]
        left = min(x for _, x, _ in frames); right = max(x + f.shape[1] for f, x, _ in frames)
        top = min(y - f.shape[0] for f, _, y in frames); bottom = max(y for _, _, y in frames)
        fw, fh = int(np.ceil(right - left)) + 2, int(np.ceil(bottom - top)) + 2
        frames = [(c, x, y) for c, (_, x, y) in zip(limit_colors([f for f, _, _ in frames], o.colors), frames)]
        strip = np.zeros((fh, fw * o.cols, 4), np.uint8)
        for c, (f, x, y) in enumerate(frames):
            px0 = min(fw - f.shape[1], max(0, round(x - left) + 1))
            py0 = min(fh - f.shape[0], max(0, round(y - top) - f.shape[0] + 1))
            cell = np.zeros((fh, fw, 4), np.uint8); cell[py0:py0 + f.shape[0], px0:px0 + f.shape[1]] = f
            strip[:, c * fw:(c + 1) * fw] = cell
            Image.fromarray(cell).save(out / "frames" / f"{name}_{c + 1}.png")
        Image.fromarray(strip).save(out / f"{name}.png")
        atlas[name] = {"file": f"{name}.png", "frames": o.cols, "width": fw, "height": fh, "fps": float(fps.get(name, 4))}
        print(name, atlas[name])
    atlas_path.write_text(json.dumps(atlas, indent=2) + "\n")


if __name__ == "__main__":
    main()
