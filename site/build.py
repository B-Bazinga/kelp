"""Builds the website into site/dist.  python site/build.py   (needs Pillow)
Plain files: one page, one stylesheet, one script, and the art. No framework and nothing loaded from elsewhere."""
import importlib.util, json, re, shutil
from pathlib import Path
from PIL import Image
HERE = Path(__file__).resolve().parent; ROOT = HERE.parent; OUT = HERE / "dist"; ART = OUT / "art"
spec = importlib.util.spec_from_file_location("proto", ROOT / "design/prototype/build.py"); proto = importlib.util.module_from_spec(spec); spec.loader.exec_module(proto)
SMALL = {"idle": "idle_s", "sleep": "sleep_s", "float": "float_s", "waiting": "idle_s", "working": "work_s", "celebrate": "wave_s", "music": "dance_s", "dance": "dance_s", "dj": "dance_s"}
BIG = ["float", "swim", "idle", "wave", "dance", "phones", "sleep", "nap"]


def icon(name, size):
    svg = (HERE / "icons" / (name.replace(":", "_") + ".svg")).read_text("utf8")
    return re.sub(r'\s(width|height)="[^"]*"', "", svg, count=2).replace("<svg", f'<svg aria-hidden="true" width="{size}" height="{size}" style="flex:none;display:block"', 1)


def clean(html):
    html = re.sub(r'<span class="pb"[^>]*data-state="(\w+)"[^>]*></span>', lambda m: f'<canvas data-pb="{SMALL.get(m[1], "idle_s")}"></canvas>', html)
    return html.replace("http://localhost:4400/a/UapBcdDlxA.png", "art/cover-low.png")


def now():
    tabs = proto.use("IslandBar", {"active": "now"})
    b = lambda cls, label, *ic: f'<button class="{cls}" aria-label="{label}">{"".join(ic)}</button>'
    return f'''<div class="now play"><div class="in"><div class="amb on"></div><div class="amb"></div><div class="veil"></div><canvas class="wave"></canvas></div>{tabs}
<div class="rec"><img class="spin" src="art/disc.png" alt=""><img class="lab" src="art/cover-low.png" alt=""><img src="art/light.png" alt=""><span class="hole"></span></div>
<div class="cov"><img class="on" src="art/cover-low.png" alt=""><img src="art/cover-low.png" alt=""></div>
<div class="mid"><div class="src"></div><h3></h3><div class="by"></div><div class="trk"><i></i></div><div class="tm"><span></span><span></span></div>
<div class="ctl">{b("bk", "Back", icon("ph:skip-back-fill", 19))}{b("pl", "Play or pause", icon("ph:play-fill", 18), icon("ph:pause-fill", 18))}{b("fw", "Forward", icon("ph:skip-forward-fill", 19))}{b("vol", "Sound", icon("ph:speaker-simple-high-fill", 18))}</div></div>
<div class="side"><p></p><p></p><canvas data-pb="dance_s"></canvas></div></div>'''


def save(im, name, colours=0):
    ART.mkdir(parents=True, exist_ok=True)
    if colours: im = im.convert("RGBA").quantize(colours, Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
    im.save(ART / name, optimize=True)


def art():
    a, pb = ROOT / "assets", ROOT / "assets/pebble"; atlas = json.loads((pb / "atlas.json").read_text()); keep = {}
    for n in BIG + sorted(set(SMALL.values())) + ["swim_s", "kelp_a", "kelp_b", "kelp_c"]:
        m = atlas[n]; keep[n] = {k: m.get(k, 0) for k in ("frames", "width", "height", "fps", "x", "y")}
        im = Image.open(pb / m["file"]).convert("RGBA")
        if m["frames"] > 12: # wrap long strips so no picture is wider than a phone can take
            w, h, cols = m["width"], m["height"], 10; rows = -(-m["frames"] // cols); g = Image.new("RGBA", (w * cols, h * rows))
            for i in range(m["frames"]): g.paste(im.crop((i * w, 0, i * w + w, h)), (i % cols * w, i // cols * h))
            im = g; keep[n]["cols"] = cols
        if n.startswith("kelp_"): # nearest the glass, so in shadow
            r, g, b, al = im.split(); im = Image.merge("RGBA", (r.point(lambda v: v * .30 + 4), g.point(lambda v: v * .44 + 14), b.point(lambda v: v * .5 + 18), al))
        save(im, f"{n}.png", 64)
    fish = json.loads((a / "props/atlas.json").read_text())["fish"]; keep["fish"] = {k: fish[k] for k in ("frames", "width", "height", "fps")}; shutil.copy(a / "props/fish.png", ART / "fish.png")
    for n in ("cove_clear", "sea_floor", "forest"): shutil.copy(a / f"scenes/{n}.png", ART / f"{n}.png")
    forest, night = (Image.open(a / f"scenes/{n}.png").convert("RGB") for n in ("forest", "night_cove")); cove = Image.open(a / "scenes/cove_clear.png").convert("RGB")
    low = Image.open(a / "scenes/cover_low_tide.png").convert("RGB"); save(low.resize((120, 120), 0), "cover-low.png")
    save(night.crop((40, 60, 160, 180)), "cover-night.png"); save(forest.crop((150, 150, 364, 270)), "cover-tab.png"); save(cove.crop((28, 50, 128, 150)), "cover-pod.png")
    for n in ("disc", "light"): save(Image.open(a / f"record/{n}.png").resize((320, 320), Image.Resampling.LANCZOS), f"{n}.png")
    i = Image.open(ART / "idle_s.png").convert("RGBA").crop((0, 0, 37, 34)); o = Image.new("RGBA", (37, 37)); o.paste(i, (2, 2)); save(o.resize((74, 74), 0), "icon.png")
    return keep


def build():
    OUT.mkdir(exist_ok=True);atlas = art()
    html = (HERE / "index.src.html").read_text("utf8").replace("{{now}}", now())
    html = re.sub(r"\{\{glance:(\w+)\}\}", lambda m: proto.use("Glance", {"kind": m[1]}), html)
    html = re.sub(r"\{\{panel:(\w+)\}\}", lambda m: proto.use(m[1], {}), html)
    html = re.sub(r"\{\{tile:([^|]+)\|([^}]+)\}\}", lambda m: proto.use("FileTile", {"kind": "image", "name": m[1], "meta": m[2]}), html)
    html = re.sub(r"\{\{i:([\w:-]+)@(\d+)\}\}", lambda m: icon(m[1], int(m[2])), html)
    (OUT / "index.html").write_text(clean(html), "utf8")
    css = "".join(c["css"] + "\n" for c in proto.COMP.values() if c["name"] not in ("Pebble", "Vinyl", "PanelNow", "Creature", "Switch", "PanelHome"))
    rules = list(dict.fromkeys(css.split("\n"))) # the same shared rules come with every component
    src = (HERE / "site.src.css").read_text("utf8").replace("{{tokens}}", proto.tokens()).replace("{{css}}", "\n".join(rules))
    (OUT / "site.css").write_text(src, "utf8")
    icons = {k: icon(v, s) for k, v, s in (("spotify", "ph:spotify-logo-fill", 15), ("ytm", "simple-icons:youtubemusic", 14), ("tab", "ph:youtube-logo-fill", 16), ("pod", "ph:apple-podcasts-logo-fill", 15), ("back", "ph:skip-back-fill", 19), ("next", "ph:skip-forward-fill", 19), ("m10", "material-symbols:replay-10-rounded", 24), ("p30", "material-symbols:forward-30-rounded", 24))}
    sound = (ROOT / "design/prototype/audio.js").read_text("utf8"); names = re.findall(r"export (?:const|function) (\w+)", sound)
    js = f"const ATLAS={json.dumps(atlas, separators=(',', ':'))},ICON={json.dumps(icons)};\nconst Sound=(()=>{{{sound.replace('export ', '')}\nreturn{{{','.join(names)}}}}})();\n" + (HERE / "site.src.js").read_text("utf8")
    (OUT / "site.js").write_text(js, "utf8")
    (OUT / "fonts").mkdir(exist_ok=True)
    for f in (ROOT / "assets/fonts").iterdir(): shutil.copy(f, OUT / "fonts" / f.name)
    for f in (HERE / "vendor").iterdir(): shutil.copy(f, OUT / f.name)
    setup = ROOT / "dist/KelpSetup.exe"
    if setup.exists(): shutil.copy(setup, OUT / setup.name)
    print("site/dist:", sum(f.stat().st_size for f in OUT.rglob("*") if f.is_file() and f.suffix != ".exe") // 1024, "KB without the installer")


build()
