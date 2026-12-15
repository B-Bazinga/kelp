"""Sends components.json to the canvas: updates what exists, creates what does not. Long markup goes through files."""
import json, pathlib, subprocess, tempfile
CLI = ["D:/Doop/runtime/node/node.exe", "D:/Doop/app/dist/cli/doop.mjs", "call"]
run = lambda a: subprocess.run(CLI + a, capture_output=True, text=True, encoding="utf8")
with tempfile.TemporaryDirectory() as d:
    for c in json.load(open("components.json")):
        f = {k: pathlib.Path(d) / k for k in ("html", "css")}
        for k, p in f.items(): p.write_text(c[k], "utf8")
        files = [f"{k}@={p.as_posix()}" for k, p in f.items()]
        r = run(["update_component", f"component={c['name']}", "props:=" + json.dumps(c["props"])] + files)
        if r.returncode: r = run(["create_component", f"name={c['name']}", f"description={c['description']}", f"width:={c['width']}", f"height:={c['height']}", "props:=" + json.dumps(c["props"])] + files)
        print(c["name"], "ok" if r.returncode == 0 else (r.stdout + r.stderr)[:300])
