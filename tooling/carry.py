"""Drags the island about, opens it in awkward places, and tries the Pouch keys, camera, notifications and screenshots, on a hidden desktop.
python tooling/carry.py [folder for pictures]"""
import ctypes as C, json, os, subprocess, sys, tempfile, time
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
import drive
from drive import u
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); R = os.path.join(ROOT, "target", "release"); H = tempfile.mkdtemp(prefix="kelp-carry-"); OUT = sys.argv[1] if len(sys.argv) > 1 else H
env = {"KELP_TEST_NO_MEDIA": "1", "KELP_TEST_CAMERA": os.path.join(ROOT, "assets", "raw", "idle.mp4"), "CLAUDE_CONFIG_DIR": H + "/claude", "CODEX_HOME": H + "/codex"}
open(H + "/settings.json", "w").write(json.dumps(dict(set_up=True, sounds=False, clipboard=False)))
def cli(*a): return subprocess.run([R + "/kelp.exe", *a], env=dict(os.environ, KELP_HOME=H), capture_output=True, timeout=20)
import atexit; d = drive.Desk(R + "/KelpApp.exe", H, env=env); atexit.register(lambda: d.alive() and d.stop()); h = d.win("Kelp"); time.sleep(1.2); W_, H_ = u.GetSystemMetrics(0), u.GetSystemMetrics(1); bad = 0
def ok(what, v, more=""):
    global bad; print("ok  " if v else "FAIL", what, more, flush=True); bad += not v
def post(m, w, x, y): u.SetPropW(C.c_void_p(h), 'pointer', C.c_void_p(int(y) << 16 | int(x))); r = d.rect(h); u.PostMessageW(h, m, w, (int(y - r[1]) & 0xFFFF) << 16 | int(x - r[0]) & 0xFFFF)
def drag(x0, y0, x1, y1, n=24):
    post(0x200, 0, x0, y0); post(0x201, 1, x0, y0); time.sleep(.03)
    for i in range(1, n + 1): post(0x200, 1, x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n); time.sleep(.016)
    time.sleep(.15); post(0x202, 0, x1, y1); time.sleep(.8)
def mid(): r = d.rect(h); return (r[0] + r[2]) / 2, r[1], r[3] - r[1]
def settings(): return json.load(open(H + "/settings.json"))
def click(x, y): post(0x200, 0, x, y); post(0x201, 1, x, y); time.sleep(.04); post(0x202, 0, x, y); time.sleep(.5)
x, y, _ = mid(); ok("hangs in the middle", abs(x - W_ / 2) < 3 and y == 0, (x, y))
drag(x, 15, 500, 600); x, y, _ = mid(); ok("follows the hand", abs(x - 500) < 30 and 500 < y < 620, (x, y, settings()["spot"])); ok("still closed", d.rect(h)[3] - d.rect(h)[1] < 80); d.shot("Kelp", OUT + "/free.png")
click(x, y + 18); r = d.rect(h); ok("opens where it floats", r[3] - r[1] > 250 and r[3] <= H_, r); d.shot("Kelp", OUT + "/free-open.png"); cli("quit"); time.sleep(1.2)
code = C.c_ulong(); drive.k.GetExitCodeProcess(C.c_void_p(d.p), C.byref(code)); ok("quits without a crash", not d.alive() and code.value == 0, hex(code.value))
d.run(R + "/KelpApp.exe", env=env); h = d.win("Kelp"); time.sleep(1.2); x, y, _ = mid(); ok("remembers the place", abs(x - 500) < 30 and 500 < y < 620, (x, y))
drag(x, y + 15, W_ - 5, H_ - 5); x, y, _ = mid(); click(x, y + 18); r = d.rect(h); ok("fits in the corner when open", r[2] <= W_ + 20 and r[3] <= H_, r); d.key("Kelp", 0x1B); time.sleep(.8)
x, y, _ = mid(); drag(x, y + 15, W_ / 2 + 12, 12); x, y, _ = mid(); ok("hangs itself up again", abs(x - W_ / 2) < 3 and y == 0 and settings()["spot"] is None, (x, y))
cli("pouch"); time.sleep(.8); ok("the Pouch opens", d.rect(h)[3] > 250); d.shot("Kelp", OUT + "/pouch.png"); d.key("Kelp", 0x1B); time.sleep(.5)
cli("camera"); time.sleep(.8); k = d.k; L = W_ / 2 - 340 * k; click(L + 209 * k, 187 * k); time.sleep(1.6); d.shot("Kelp", OUT + "/camera.png"); click(L + 172 * k, 189 * k); time.sleep(1.5); p = os.listdir(H + "/pictures") if os.path.exists(H + "/pictures") else []; ok("takes a photo", len(p) == 1, p); d.shot("Kelp", OUT + "/photo.png"); d.key("Kelp", 0x1B); time.sleep(.8)
cli("screenshot"); time.sleep(1.6); d.shot("Kelp", OUT + "/note.png"); ok("tells about the screenshot", d.rect(h)[3] > 55, d.rect(h)); p = os.listdir(H + "/pictures"); ok("saves the screen", len(p) == 2, p)
cli("snip"); time.sleep(.9); s = d.win("Kelp screenshot"); ok("shows the frozen screen", bool(s))
if s:
    def at(m, w, x, y): u.PostMessageW(s, m, w, int(y) << 16 | int(x))
    at(0x200, 0, 300, 300); at(0x201, 1, 300, 300)
    for i in range(10): at(0x200, 1, 300 + i * 40, 300 + i * 25); time.sleep(.02)
    time.sleep(.1); d.shot("Kelp screenshot", OUT + "/snip.png"); at(0x202, 0, 660, 525); time.sleep(1.4); p = sorted(os.listdir(H + "/pictures")); ok("saves the part", len(p) == 3 and not d.win("Kelp screenshot", 0), p)
    from PIL import Image; sizes = [Image.open(H + "/pictures/" + f).size for f in p]; ok("the part has the right size", (360, 225) in sizes, sizes)
ok("alive", d.alive(), d.mem()); cli("quit"); time.sleep(1.2); ok("quits", not d.alive()); d.alive() and d.stop(); print("bad:", bad); sys.exit(bool(bad))
