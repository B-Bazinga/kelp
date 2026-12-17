"""Presses every control on every settings page, on a hidden desktop, and says which one stopped Kelp.
python tooling/press_all.py [folder for pictures]"""
import json, os, random, subprocess, sys, tempfile, time
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
import drive
R = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "target", "release"); H = tempfile.mkdtemp(prefix="kelp-press-"); OUT = sys.argv[1] if len(sys.argv) > 1 else None
env = {"KELP_TEST_NO_MEDIA": "1", "CLAUDE_CONFIG_DIR": H + "/claude", "CODEX_HOME": H + "/codex", "GEMINI_CLI_HOME": H}
open(H + "/settings.json", "w").write(json.dumps(dict(set_up=True, sounds=False, clipboard=False)))
def cli(*a): return subprocess.run([R + "/kelp.exe", *a], env=dict(os.environ, KELP_HOME=H), capture_output=True, timeout=20)
d = None
def start():
    global d
    if d is None: d = drive.Desk(R + "/KelpApp.exe", H, env=env)
    else: d.run(R + "/KelpApp.exe", env=env)
    d.win("Kelp"); time.sleep(1); cli("settings"); assert d.win("Kelp settings"); time.sleep(.6)
import atexit; atexit.register(lambda: d.alive() and d.stop()); start(); bad = []
PAGES = ["General", "Widgets", "Shortcuts", "Notifications", "Music", "Pouch", "Time", "Agents", "Pebble", "Performance"]
for n, name in enumerate(PAGES):
    d.click("Kelp settings", 100, 95 + n * 46); time.sleep(.3)
    if OUT: d.shot("Kelp settings", f"{OUT}/set{n}.png")
    for y in range(110, 650, 26):
        for x in (930, 890, 850, 800, 740, 690, 640, 400, 300):
            d.click("Kelp settings", x, y, .03)
            if d.alive() and d.win("Kelp settings", 0): continue
            time.sleep(.3)
            if d.alive(): cli("settings"); time.sleep(.4); d.click("Kelp settings", 100, 95 + n * 46); continue
            bad.append((name, x, y)); print("KELP STOPPED:", name, "at", x, y, flush=True); start(); d.click("Kelp settings", 100, 95 + n * 46)
    d.key("Kelp settings", 0x41); print(name, "ok" if not any(b[0] == name for b in bad) else "FAILED", d.mem(), flush=True)
print("settings kept:", open(H + "/settings.json").read().replace("\n", " ")[:900]); cli("quit"); time.sleep(1.5); print("quit cleanly:", not d.alive())
if d.alive(): d.stop()
sys.exit(bool(bad))
