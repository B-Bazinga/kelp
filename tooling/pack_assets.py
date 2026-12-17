"""Prepares fonts for the app. Icons: tooling/icons_rs.py.  python tooling/pack_assets.py FONT_SOURCE_DIR
Fonts: fixed weights cut from the variable originals, Latin letters only, each under its own family name."""
import pathlib, sys
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools import subset
ROOT = pathlib.Path(__file__).parent.parent; SRC = pathlib.Path(sys.argv[1]); OUT = ROOT / "assets/fonts"
FONTS = [("np.ttf", "KelpSign", {"wght": 800}, "sign"), ("hg.ttf", "KelpText", {"wght": 450}, "text"), ("hg.ttf", "KelpStrong", {"wght": 620}, "bold"), ("mm.ttf", "KelpTime", {"wght": 500, "wdth": 100}, "time")]
for src, fam, axes, out in FONTS:
    f = instantiateVariableFont(TTFont(SRC / src), axes)
    o = subset.Options(); o.layout_features = ["kern", "liga", "mark", "mkmk", "ccmp", "locl", "zero"]; o.name_IDs = ["*"]; o.hinting = False
    s = subset.Subsetter(o); s.populate(unicodes=[*range(0x20, 0x250), *range(0x2010, 0x2028), 0x2030, 0x2039, 0x203A, 0x20AC, 0x2122, 0x2190, 0x2191, 0x2192, 0x2193, 0x2212, 0x2026]); s.subset(f)
    for r in list(f["name"].names):
        if r.nameID in (1, 16, 4): r.string = fam
        elif r.nameID in (2, 17): r.string = "Regular"
        elif r.nameID == 6: r.string = fam.replace(" ", "")
        elif r.nameID in (21, 22, 25): f["name"].names.remove(r)
    f["OS/2"].usWeightClass = 400; f["OS/2"].fsSelection = 0x40; f["head"].macStyle = 0
    if "STAT" in f: del f["STAT"]
    f.save(OUT / f"{out}.ttf"); print(out, (OUT / f"{out}.ttf").stat().st_size // 1024, "KB")
