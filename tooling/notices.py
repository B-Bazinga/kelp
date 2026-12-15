"""Writes THIRD-PARTY.txt: the licences of everything that ends up inside Kelp."""
import json, pathlib, subprocess
root = pathlib.Path(__file__).resolve().parent.parent
meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc"], cwd=root, capture_output=True, check=True).stdout)
pk = {p["id"]: p for p in meta["packages"]}; nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}; seen, todo = set(), list(meta["workspace_members"])
while todo:
    i = todo.pop()
    if i in seen: continue
    seen.add(i); macro = any("proc-macro" in t["kind"] for t in pk[i]["targets"])
    if not macro: todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
used = sorted((pk[i] for i in seen if pk[i]["source"] and not any("proc-macro" in t["kind"] for t in pk[i]["targets"])), key=lambda p: p["name"])
out = ["Kelp includes the work of other people. Thank you to all of them.\n", "LIBRARIES\n"] + [f"  {p['name']} {p['version']}, {p['license']}, {p['repository'] or ''}" for p in used]
texts = {}
for p in used:
    d = pathlib.Path(p["manifest_path"]).parent; f = [x for x in sorted(d.iterdir()) if x.is_file() and x.name.lower().startswith(("license", "licence", "copying", "unlicense"))]
    mit = [x for x in f if "mit" in x.name.lower()] or [x for x in f if "apache" not in x.name.lower()] or f
    for x in mit[:1]: texts.setdefault(x.read_text("utf8", "replace").strip(), []).append(p["name"])
    own = root / "assets/licences" / f"LIB-{p['name'].split('_')[0]}.txt"
    if not f and own.exists(): texts.setdefault(own.read_text("utf8").strip(), []).append(p["name"]); continue
    if not f: print("no licence file in", p["name"], p["license"])
for t, n in texts.items(): out.append(f"\n\n{'-' * 78}\nFor {', '.join(dict.fromkeys(n))}\n\n{t}")
for f in sorted((root / "assets").rglob("*.txt")):
    if f.name.startswith(("OFL", "LICENSE")): out.append(f"\n\n{'-' * 78}\nFor the {'font' if f.name.startswith('OFL') else 'icons'} {f.stem.split('-', 1)[1]}\n\n{f.read_text('utf8').strip()}")
(root / "THIRD-PARTY.txt").write_text("\n".join(out) + "\n", "utf8", newline="\r\n"); print(len(used), "libraries", len(texts), "texts")
