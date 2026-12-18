"""Prepares the website's pictures and fonts in site/src/art and site/src/fonts.   python tooling/site_art.py   (Pillow, fontTools, brotli)"""
import json, shutil
from pathlib import Path
from PIL import Image
from fontTools.ttLib import TTFont
ROOT = Path(__file__).resolve().parent.parent; A = ROOT / "assets"; OUT = ROOT / "site/src/art"; OUT.mkdir(parents=True, exist_ok=True); F = ROOT / "site/src/fonts"; F.mkdir(exist_ok=True)
atlas = json.loads((A / "pebble/atlas.json").read_text()); props = json.loads((A / "props/atlas.json").read_text()); keep = {}
def grid(name, im, m, cols=8):
    """No picture is wider than a phone can take, so long strips wrap."""
    w, h, n = m["width"], m["height"], m["frames"]; c = min(cols, n); g = Image.new(im.mode, (w * c, h * -(-n // c)))
    if im.mode == "P": g.putpalette(im.getpalette())
    for i in range(n): g.paste(im.crop((i * w, 0, i * w + w, h)), (i % c * w, i // c * h))
    g.save(OUT / f"{name}.png", optimize=True, **({"transparency": im.info["transparency"]} if im.mode == "P" else {})); keep[name] = dict(frames=n, w=w, h=h, fps=m["fps"], x=m.get("x", 0), y=m.get("y", 0), mid=m.get("mid", 0), z=m.get("z", 1), cols=c)
for n in ("idle", "wave", "groove", "dance", "phones", "work", "nap", "sleep", "float", "swim"):
    grid(n, Image.open(A / f"pebble/{n}.png"), {**atlas[n], "z": 2})
for n in ("idle", "wave", "work", "sleep", "dance"): grid(n + "_s", Image.open(A / f"pebble/{n}_s.png").convert("RGBA"), atlas[n + "_s"])
for n in ("fish", "bigfish", "jelly"): grid(n, Image.open(A / "props" / props[n]["file"]).convert("RGBA"), {"frames": 4, **props[n]})
for n in ("cove_clear", "sea_floor", "night_cove"): shutil.copy(A / f"scenes/{n}.png", OUT / f"{n}.png")
for n in ("sunset", "aurora", "reef", "rain"): shutil.copy(A / f"stage/{n}.png", OUT / f"stage_{n}.png")
rgb = lambda n: Image.open(A / f"scenes/{n}.png").convert("RGB")
def cover(im, name): im.quantize(96, Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).save(OUT / f"{name}.png", optimize=True)
cover(rgb("cover_low_tide"), "cover_low"); cover(rgb("night_cove").crop((80, 120, 320, 360)), "cover_night"); cover(rgb("forest").crop((150, 150, 364, 270)), "cover_tab"); cover(rgb("cove_clear").crop((56, 100, 256, 300)), "cover_pod"); cover(Image.open(A / "stage/sunset.png").convert("RGB").crop((585, 95, 785, 295)), "cover_road")
for n in ("disc", "light"): Image.open(A / f"record/{n}.png").convert("RGBA").resize((400, 400), Image.Resampling.LANCZOS).save(OUT / f"{n}.webp", quality=88, method=6)
p = Image.open(A / "pebble/idle.png").convert("RGBA").crop((0, 0, atlas["idle"]["width"], 96)); box = p.getbbox(); p = p.crop(box); s = max(p.size) + 4; o = Image.new("RGBA", (s, s)); o.paste(p, ((s - p.width) // 2, (s - p.height) // 2)); (ROOT / "site/public").mkdir(exist_ok=True); o.resize((s * 2, s * 2), 0).save(ROOT / "site/public/icon.png", optimize=True)
(OUT / "atlas.json").write_text(json.dumps(keep, separators=(",", ":")))
for n in ("sign", "text", "bold", "time"): f = TTFont(A / f"fonts/{n}.ttf"); f.flavor = "woff2"; f.save(F / f"{n}.woff2")
for f in (A / "fonts").glob("OFL*"): shutil.copy(f, ROOT / "site/public" / f.name)
print(sum(f.stat().st_size for d in (OUT, F) for f in d.iterdir()) // 1024, "KB")
