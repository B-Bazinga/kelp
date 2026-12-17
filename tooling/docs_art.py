"""Puts real pictures of Kelp on a painting, for the guide on the website.
KELP_SHOTS_CLEAR=1 tooling/shots.sh <folder> 2   then   python tooling/docs_art.py <folder>   (Pillow)"""
import sys
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SHOTS, OUT = Path(sys.argv[1]), ROOT / "site/src/art"
W = 1480  # twice the width of the reading column

# name in the guide: (picture, painting, how tall, how much larger than in the app)
ISLAND = {
    "doc_rest": ("pill-rest", "cove_clear", 250, 1.5),
    "doc_free": ("pill-free", "cove_clear", 250, 1.5),
    "doc_music": ("tab-now-0", "night_cove", 560, 1),
    "doc_pouch": ("tab-pouch", "cove_clear", 560, 1),
    "doc_camera": ("tab-shot", "night_cove", 560, 1),
    "doc_time": ("tab-time", "cove_clear", 560, 1),
    "doc_agents": ("tab-agents", "night_cove", 560, 1),
    "doc_waiting": ("pill-waiting", "night_cove", 250, 1.5),
    "doc_notes": ("pill-note", "cove_clear", 250, 1.5),
    "doc_widgets": ("own-bar", "cove_clear", 560, 1),
    "doc_left": ("quota-all", "cove_clear", 560, 1),
    "doc_quiet": ("quiet-last", "cove_clear", 560, 1),
    "doc_scene": ("scene-own-1", "night_cove", 560, 1),
}


def painting(name, h):
    """The part around the waterline, with each of its pixels kept whole."""
    im = Image.open(ROOT / f"assets/scenes/{name}.png").convert("RGB")
    w, t = W // 2, h // 2
    top = 310 - round(t * 0.82)
    return im.crop(((im.width - w) // 2, top, (im.width + w) // 2, top + t)).resize((W, h), Image.Resampling.NEAREST)


for name, (shot, back, h, k) in ISLAND.items():
    if not (SHOTS / f"{shot}.png").exists():
        continue  # only the pictures that were drawn again
    im = Image.open(SHOTS / f"{shot}.png").convert("RGBA")
    if k != 1:
        im = im.resize((round(im.width * k), round(im.height * k)), Image.Resampling.LANCZOS)
    o = painting(back, h).convert("RGBA")
    cut = im.crop(((im.width - W) // 2, 0, (im.width + W) // 2, h))
    o.alpha_composite(cut)
    o.convert("RGB").save(OUT / f"{name}.webp", quality=90, method=6)
    print(name, (OUT / f"{name}.webp").stat().st_size // 1024, "KB")
