"""Draws the moving pictures of the README into docs/images, from the art in assets/.
python tooling/readme_art.py   (Pillow)"""
import json, math
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
A, OUT = ROOT / "assets", ROOT / "docs/images"
ATLAS = json.loads((A / "pebble/atlas.json").read_text())
OUT.mkdir(parents=True, exist_ok=True)


def strip(name):
    m = ATLAS[name]
    im = Image.open(A / "pebble" / m["file"]).convert("RGBA")
    return [im.crop((i * m["width"], 0, (i + 1) * m["width"], m["height"])) for i in range(m["frames"])], m["fps"]


def save(frames, name, fps, clear=False):
    """One palette for all frames, so nothing flickers and only what moves is stored."""
    w, h = frames[0].size
    pick = frames[:: max(1, len(frames) // 6)]
    board = Image.new("RGB", (w, h * len(pick)))
    for i, f in enumerate(pick):
        board.paste(f, (0, i * h), f if f.mode == "RGBA" else None)
    pal = board.quantize(127 if clear else 255, Image.Quantize.MEDIANCUT)
    out = []
    for f in frames:
        q = f.convert("RGB").quantize(palette=pal, dither=Image.Dither.NONE)
        if clear:
            q.paste(255, mask=f.getchannel("A").point(lambda a: 255 if a < 128 else 0))
        out.append(q)
    extra = {"transparency": 255, "disposal": 2} if clear else {"disposal": 1}
    out[0].save(OUT / name, save_all=True, append_images=out[1:], duration=round(1000 / fps / 10) * 10, loop=0, optimize=False, **extra)
    print(name, out[0].size, (OUT / name).stat().st_size // 1024, "KB")


# The banner: Pebble on the water, under an island that hangs from the top edge.
cove = Image.open(A / "scenes/cove_clear.png").convert("RGB").crop((0, 40, 960, 440))
font = lambda n, s: ImageFont.truetype(str(A / f"fonts/{n}.ttf"), s)
d = ImageDraw.Draw(cove)
d.text((480, 104), "Kelp", font=font("sign", 112), fill="#0C1F1A", anchor="mm")
d.text((480, 352), "A dynamic island for Windows, kept afloat by a sea otter", font=font("bold", 23), fill="#F4F8F1", anchor="mm")
big = Image.new("L", (196 * 4 + 160, 38 * 4))
p = ImageDraw.Draw(big)
p.rounded_rectangle((80, -100, 80 + 196 * 4, 38 * 4 - 1), 19 * 4, fill=255)
for x, c in ((0, 0), (80 + 196 * 4, 80)):  # the small corners that meet the edge
    p.rectangle((x, 0, x + 80, 80), fill=255)
    p.ellipse((x - 80 + c, 0, x + 80 + c, 160), fill=0)
pill = big.resize((big.width // 4, 38), Image.Resampling.LANCZOS)
art = Image.open(A / "scenes/cover_low_tide.png").convert("RGB").resize((26, 26), Image.Resampling.LANCZOS)
floats, fps = strip("float")
dances, _ = strip("dance_s")
frames = []
for i, otter in enumerate(floats):
    f = cove.copy()
    f.paste("#070B0A", (480 - pill.width // 2, 0), pill)
    x = 480 - 98
    f.paste(art, (x + 10, 6))
    ImageDraw.Draw(f).text((x + 46, 19), "Low Tide", font=font("bold", 14), fill="#F4F8F1", anchor="lm")
    little = dances[i % len(dances)].crop((0, 0, 41, 46)).resize((29, 33), Image.Resampling.NEAREST)
    f.paste(little, (x + 118, 5), little)
    for k in range(4):
        h = 5 + round(5 * (1 + math.sin(2 * math.pi * (i * (3 + k) / len(floats)) + k * 1.7)) / 2 * 1.6)
        ImageDraw.Draw(f).rounded_rectangle((x + 158 + k * 6, 19 - h // 2 - 1, x + 160 + k * 6, 19 + h // 2 + 1), 1, fill="#7D9A90")
    f.paste(otter, (480 - otter.width // 2, 272 - 118 + round(2 * math.sin(2 * math.pi * i / len(floats)))), otter)
    frames.append(f)
save(frames, "banner.gif", fps)

# Pebble beside the chapters.
for move in ("phones", "work", "sleep", "wave", "groove", "swim"):
    m, fps = strip(move + "_m")
    save([f.resize((f.width * 2, f.height * 2), Image.Resampling.NEAREST) for f in m], f"pebble-{move}.gif", fps, clear=True)
Image.open(A / "brand/icon_512.png").convert("RGBA").resize((128, 128), Image.Resampling.LANCZOS).save(OUT / "icon.png", optimize=True)
