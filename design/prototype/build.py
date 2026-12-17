"""Packs each prototype into one file that opens with a double click.  python build.py
Reuses the canvas components (design/doop/components.json) and the art in assets/, so there is one source for each."""
import base64, json, pathlib, re, sys
HERE = pathlib.Path(__file__).parent; ROOT = HERE.parent.parent; DOOP = HERE.parent / "doop"; OUT = HERE / "dist"
ICONS = DOOP / ".icons"
COMP = {c["name"]: c for c in json.loads((DOOP / "components.json").read_text("utf8"))}
ATLAS = json.loads((ROOT / "assets/mascot/atlas.json").read_text())
extra = ROOT / "assets/props/atlas.json"
if extra.exists(): ATLAS |= json.loads(extra.read_text())


def uri(p):
    return "data:image/png;base64," + base64.b64encode((ROOT / "assets" / p).read_bytes()).decode()


def art(name):
    for d in ("mascot", "props", "scenes"):
        if (ROOT / "assets" / d / f"{name}.png").exists(): return f"{d}/{name}.png"
    return "scenes/sea_floor.png"


IMAGES = {n: uri(art(n)) for n in ["cove_clear", "sea_floor", "cover_low_tide", "night_cove", "fish"]}


def icon(name, size):
    f = ICONS / (name.replace(":", "_") + ".svg")
    if not f.exists():
        import urllib.request
        s, n = name.split(":"); f.write_bytes(urllib.request.urlopen(f"http://localhost:4400/icons/iconify/{s}/{n}.svg").read())
    svg = re.sub(r'\s(width|height)="[^"]*"', "", f.read_text(), count=2)
    return svg.replace("<svg", f'<svg aria-hidden="true" width="{size}" height="{size}" style="flex:none;display:block"', 1)


def use(name, props):
    """Expand one canvas component with its props, including nested components."""
    c = COMP[name]; html = c["html"]
    for p in c["props"]:
        v = props.get(p["name"])
        if v is None: continue
        if p["type"] == "enum": html = re.sub(rf'data-{p["name"]}="[^"]*"', f'data-{p["name"]}="{v}"', html, count=1)
        else: html = re.sub(rf'(data-doop-prop="{p["name"]}"[^>]*>)[^<]*', lambda m: m[1] + v, html, count=1)
    return expand(html)


def expand(html):
    return re.sub(r'<doop-use component="(\w+)"([^>]*)></doop-use>', lambda m: use(m[1], dict(re.findall(r'([\w-]+)="([^"]*)"', m[2]))), html)


def css():
    t = "".join(c["css"] + "\n" for c in COMP.values())
    sprites = "".join(f'.pb[data-state="{k}"]{{--w:{v["width"]};--h:{v["height"]};--d:{v["frames"]/v["fps"]:.2f}s;background-image:url({uri(art(k))})}}\n' for k, v in ATLAS.items() if k not in IMAGES)
    return re.sub(r'\.pb\[data-state="\w+"\]\{[^}]*\}', "", t) + sprites


def modules(entry):
    """Bundle the small ES modules into one script, dependencies first."""
    seen, out = [], []
    def add(f):
        if f in seen: return
        seen.append(f); src = (HERE / f).read_text("utf8")
        for d in re.findall(r"from '\./([\w.]+)'", src): add(d)
        src = re.sub(r"import \{([^}]*)\} from '\./(\w+)\.js';?", lambda m: f"const {{{m[1]}}} = M_{m[2]};", src)
        src = re.sub(r"import \* as (\w+) from '\./(\w+)\.js';?", r"const \1 = M_\2;", src)
        names = re.findall(r"export (?:const|function|class) (\w+)", src)
        out.append(f"const M_{f[:-3]} = (() => {{\n{src.replace('export ', '')}\nreturn {{ {', '.join(names)} }};\n}})();")
    add(entry)
    head = f"const IMG={json.dumps(IMAGES)},ATLAS={json.dumps(ATLAS)},ICON={json.dumps({'on': icon('ph:speaker-high-fill', 18), 'off': icon('ph:speaker-slash-fill', 18)})};\n"
    return "<script>\n" + head + "\n".join(out) + "\n</script>"


def tokens():
    return ":root{" + "".join(f'{t["name"]}:{t["value"]};' for t in json.loads((DOOP / "tokens.json").read_text("utf8"))) + "}"


def build(name):
    t = (HERE / f"{name}.html").read_text("utf8")
    t = t.replace("{{tokens}}", tokens()).replace("{{css}}", css())
    t = t.replace("{{tiles}}", "".join(f"<div>{m}</div>" for m in re.findall(r'<doop-use component="FileTile"[^>]*></doop-use>', COMP["PanelPouch"]["html"])))
    t = re.sub(r"\{\{c:(\w+)([^}]*)\}\}", lambda m: use(m[1], dict(re.findall(r'(\w+)="([^"]*)"', m[2]))), t)
    t = re.sub(r"\{\{pebble:(\w+):(\d)\}\}", lambda m: use("Pebble", {"state": m[1], "scale": m[2]}), expand(t))
    t = re.sub(r"\{\{i:([\w:-]+?)@(\d+)\}\}", lambda m: icon(m[1], int(m[2])), t)
    t = re.sub(r"\{\{img:([^}]+)\}\}", lambda m: uri(m[1]), t)
    t = re.sub(r"\{\{script:([\w.]+)\}\}", lambda m: modules(m[1]), t)
    for host, n in ((m, a) for m, a in re.findall(r"(http://localhost:4400/a/([\w-]+)\.png)", t)): # art that the canvas hosts
        local = next(l.split()[1] for l in (DOOP / "assets.txt").read_text().splitlines() if n in l) if n != "UapBcdDlxA" else "../../assets/scenes/cover_low_tide.png"
        t = t.replace(host, uri(local.split("assets/")[1]))
    OUT.mkdir(exist_ok=True); (OUT / f"{name}.html").write_text(t, "utf8"); print(name, f"{len(t) / 1024:.0f} KB")


if __name__ == "__main__":
    for n in sys.argv[1:] or [f.stem for f in HERE.glob("*.html")]: build(n)
