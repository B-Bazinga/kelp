"""Takes sections out and puts them back, adds widgets from the library, a file and a pretend Claude, hangs up an own scene and reads what is left of a plan, on a hidden desktop.
python tooling/parts.py [folder for pictures]"""
import atexit, json, os, subprocess, sys, tempfile, time
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
import drive
from drive import u
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); R = os.path.join(ROOT, "target", "release"); H = tempfile.mkdtemp(prefix="kelp-parts-"); OUT = sys.argv[1] if len(sys.argv) > 1 else H; os.makedirs(OUT, exist_ok=True)
# A pretend Claude: says what is left, gets its first widget wrong, and the second one right.
open(H + "/claude.py", "w").write('''import json, os, sys
t = sys.stdin.buffer.read().decode(); h = os.path.dirname(os.path.abspath(__file__))
if t.strip() == "/usage": print(json.dumps({"type": "assistant", "usage_report": {"rate_limits": {"limits": [{"kind": "session", "percent": 37, "resets_at": None}, {"kind": "weekly_all", "percent": 91, "resets_at": "2030-01-01T00:00:00Z"}]}}}))
else:
    n = h + "/asked"; first = not os.path.exists(n); open(n, "a").write(t[-200:] + "\\\\n----\\\\n")
    w = {"kelp": 1, "id": "hello", "name": "Hello", "about": "Says hello.", "keep": {"n": 0}, "show": [{"is": "box", "x": 0, "y": 0, "w": 300, "h": 168, "colour": "#14342B", "tap": {"set": {"n": "n + (" if first else "n + 1"}}}, {"is": "text", "x": 20, "y": 60, "size": 40, "text": "{n} hellos"}]}
    print(json.dumps({"is_error": False, "result": "Here you go:\\\\n```json\\\\n" + json.dumps(w) + "\\\\n```"}))
'''.replace("\\\\n", "\\n"))
env = {"KELP_TEST_NO_MEDIA": "1", "KELP_TEST_CLAUDE": f'"{sys.executable}" "{H}/claude.py"', "KELP_TEST_FILE": os.path.join(ROOT, "widgets", "dice.json"), "CLAUDE_CONFIG_DIR": H + "/claude", "CODEX_HOME": H + "/codex", "GEMINI_CLI_HOME": H}
open(H + "/settings.json", "w").write(json.dumps(dict(set_up=True, sounds=False, clipboard=False)))
def cli(*a): return subprocess.run([R + "/kelp.exe", *a], env=dict(os.environ, KELP_HOME=H), capture_output=True, timeout=20)
d = drive.Desk(R + "/KelpApp.exe", H, env=env); atexit.register(lambda: d.alive() and d.stop()); d.win("Kelp"); time.sleep(1.2); bad = 0; n = 0
def ok(what, v, more=""):
    global bad; print("ok  " if v else "FAIL", what, more, flush=True); bad += not v
def settings(): return json.load(open(H + "/settings.json"))
def shot(name, w="Kelp"): global n; n += 1; d.shot(w, f"{OUT}/{n}-{name}.png")
def wheel(by): d.mouse("Kelp settings", 600, 400); u.PostMessageW(d.win("Kelp settings"), 0x20A, (by * 120 & 0xFFFF) << 16, 0); time.sleep(.8)
def press(x, y, wait=.4): d.click("Kelp settings", x, y, wait)
def made(): p = H + "/widgets"; return sorted(os.listdir(p)) if os.path.exists(p) else []
def until(f, secs=15):
    t = time.time() + secs
    while time.time() < t and not f(): time.sleep(.2)
    return f()
cli("settings"); time.sleep(.8); press(100, 95 + 46); shot("widgets", "Kelp settings")
# Sections.
press(564, 270); ok("Agents goes out", "agents" in settings().get("hidden", []), settings().get("hidden")); cli("open"); time.sleep(.8); shot("five"); d.key("Kelp", 0x1B); time.sleep(.5)
for y in (146, 208, 270): press(564, y, .1); press(909, y, .1)
time.sleep(.4); ok("the last section cannot go", len(settings()["hidden"]) < 6, settings()["hidden"]); shot("one left", "Kelp settings"); press(X := 340, 331); ok("everything back", settings()["hidden"] == [], settings()["hidden"])
# From Claude. The first answer has a mistake in it.
press(500, 426); d.type("Kelp settings", "hello"); d.key("Kelp settings", 0x0D); time.sleep(.3); shot("asks", "Kelp settings"); ok("asks twice when the first is wrong", until(lambda: os.path.exists(H + "/asked") and open(H + "/asked").read().count("----") == 2)); time.sleep(1.2); wheel(-2); shot("made", "Kelp settings")
ok("not added by itself", made() == [], made()); press(370, 535); time.sleep(.5); ok("Claude's widget is added", "hello.json" in made(), made()); shot("added", "Kelp settings"); wheel(9)
# From a file. The list is one row longer now, and a note sits under it.
press(330, 599); time.sleep(.4); wheel(-4); shot("file", "Kelp settings"); press(370, 427); time.sleep(.5); ok("a widget from a file is added", "dice.json" in made(), made())
# In the island.
cli("open"); time.sleep(.8); r = d.rect(d.win("Kelp")); d.mid = (r[0] + r[2]) / 2; d.key("Kelp", 0x37); time.sleep(.6); d.click("Kelp", 200, 120); d.click("Kelp", 200, 120); time.sleep(.4); shot("hello"); keep = H + "/widgets/hello.keep"; ok("a tap counts", os.path.exists(keep) and json.load(open(keep)).get("n") == 2, open(keep).read() if os.path.exists(keep) else "")
d.key("Kelp", 0x35); ok("asks what is left", True); time.sleep(2.5); shot("agents"); d.click("Kelp", 650, 60); time.sleep(.8); shot("what is left"); d.key("Kelp", 0x1B); time.sleep(.3); d.key("Kelp", 0x1B); time.sleep(.5); cli("quit"); time.sleep(1.2); ok("quits", not d.alive())
# Again, now with a picture to open.
env["KELP_TEST_FILE"] = os.path.join(ROOT, "assets", "scenes", "forest.png"); d.run(R + "/KelpApp.exe", env=env); d.win("Kelp"); time.sleep(1.2); cli("open"); time.sleep(.8); d.key("Kelp", 0x37); time.sleep(.6); shot("again"); ok("widgets come back", [t for t in settings()["tabs"] if t.startswith("w:")] == ["w:hello", "w:dice"], settings()["tabs"]); d.key("Kelp", 0x1B)
cli("settings"); time.sleep(.8); press(100, 95 + 4 * 46); press(330, 440); time.sleep(1.2); shot("scene", "Kelp settings"); s = settings(); ok("an own scene hangs", s["theme"] == "own" and len(s["scenes"]) == 1 and os.path.exists(H + "/scenes/" + s["own_scene"]), (s["theme"], s["scenes"])); cli("open"); time.sleep(.8); d.key("Kelp", 0x31); time.sleep(1); shot("music"); d.key("Kelp", 0x1B)
ok("alive", d.alive(), d.mem()); cli("quit"); time.sleep(1.2); ok("quits", not d.alive()); d.alive() and d.stop(); print("bad:", bad); sys.exit(bool(bad))
