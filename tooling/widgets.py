"""Gathers every widget in widgets/ into widgets/index.json, which the app and the web page read.  python tooling/widgets.py
GitHub runs this for every widget that is sent in (.github/workflows/widgets.yml)."""
import json, pathlib, sys
R = pathlib.Path(__file__).resolve().parent.parent / "widgets"; FIRST = ["feed-pebble", "water", "pixel-clock", "habits", "moon", "money", "github-stars", "days-until"]; KINDS = ["Fun", "Health", "Time", "Nature", "Useful", "Coding"]
all, bad = [], []
for p in sorted(R.glob("*.json")):
    if p.name in ("index.json", "sums.json"): continue  # the result, and the sums for the tests
    try: w = json.loads(p.read_text("utf8"))
    except ValueError as e: bad.append(f"{p.name} is not JSON: {e}"); continue
    if not isinstance(w, dict): bad.append(f"{p.name} has to be one widget."); continue
    w.setdefault("id", p.stem); w.setdefault("kind", "Useful")
    if w["id"] != p.stem: bad.append(f'{p.name} needs "id": "{p.stem}", the same as the name of the file.')
    for k in ("name", "about"):
        if not isinstance(w.get(k), str) or not w[k].strip(): bad.append(f"{p.name} needs `{k}`.")
    if w["kind"] not in KINDS: bad.append(f"{p.name} needs a `kind`: {', '.join(KINDS)}.")
    all.append(w)
if bad: sys.exit("\n".join(bad))
all.sort(key=lambda w: (FIRST.index(w["id"]) if w["id"] in FIRST else 99, w["name"]))
(R / "index.json").write_text("[\n" + ",\n".join(json.dumps(w, ensure_ascii=False, separators=(",", ":")) for w in all) + "\n]\n", "utf8", newline="\n"); print(len(all), "widgets")
