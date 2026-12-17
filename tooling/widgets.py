"""Gathers every widget in widgets/ into widgets/index.json, which the app and the web page read.  python tooling/widgets.py"""
import json, pathlib
R = pathlib.Path(__file__).resolve().parent.parent / "widgets"; FIRST = ["feed-pebble", "water", "pixel-clock", "habits", "moon", "money", "github-stars", "days-until"]
all = [json.loads(p.read_text("utf8")) for p in sorted(R.glob("*.json")) if p.name != "index.json"]; all.sort(key=lambda w: (FIRST.index(w["id"]) if w["id"] in FIRST else 99, w["name"]))
(R / "index.json").write_text("[\n" + ",\n".join(json.dumps(w, ensure_ascii=False, separators=(",", ":")) for w in all) + "\n]\n", "utf8", newline="\n"); print(len(all), "widgets")
