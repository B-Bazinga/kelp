"""Drags the tabs of the open island about, on a hidden desktop, and checks that the order is kept.
python tooling/tabs.py [folder for pictures]"""
import atexit, ctypes as C, json, os, subprocess, sys, tempfile, time
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
import drive
from drive import u
R = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "target", "release"); H = tempfile.mkdtemp(prefix="kelp-tabs-"); OUT = sys.argv[1] if len(sys.argv) > 1 else H; os.makedirs(OUT, exist_ok=True)
env = {"KELP_TEST_NO_MEDIA": "1", "CLAUDE_CONFIG_DIR": H + "/claude", "CODEX_HOME": H + "/codex", "GEMINI_CLI_HOME": H}; FIRST = ["music", "pouch", "camera", "time", "agents", "home"]
open(H + "/settings.json", "w").write(json.dumps(dict(set_up=True, sounds=False, clipboard=False)))
def cli(*a): return subprocess.run([R + "/kelp.exe", *a], env=dict(os.environ, KELP_HOME=H), capture_output=True, timeout=20)
d = drive.Desk(R + "/KelpApp.exe", H, env=env); atexit.register(lambda: d.alive() and d.stop()); h = d.win("Kelp"); time.sleep(1.2); bad = 0; n = 0
def ok(what, v, more=""):
    global bad; print("ok  " if v else "FAIL", what, more, flush=True); bad += not v
def order(): return json.load(open(H + "/settings.json")).get("tabs")
def at(i, y=22): r = d.rect(h); return (r[0] + r[2]) / 2 + (-340 + 40 + i * 44) * d.k, r[1] + y * d.k
def post(m, w, x, y): u.SetPropW(C.c_void_p(h), 'pointer', C.c_void_p(int(y) << 16 | int(x))); r = d.rect(h); u.PostMessageW(h, m, w, (int(y - r[1]) & 0xFFFF) << 16 | int(x - r[0]) & 0xFFFF)
def shot(name): global n; n += 1; d.shot("Kelp", f"{OUT}/{n}-{name}.png")
def drag(a, b, name=None):
    (x0, y0), (x1, y1) = at(a), at(b); post(0x200, 0, x0, y0); post(0x201, 1, x0, y0); time.sleep(.03)
    for i in range(1, 25):
        post(0x200, 1, x0 + (x1 - x0) * i / 24, y0); time.sleep(.016)
        if name and i == 14: shot(name)
    time.sleep(.1); post(0x202, 0, x1, y1); time.sleep(.7)
def click(i): x, y = at(i); post(0x200, 0, x, y); post(0x201, 1, x, y); time.sleep(.04); post(0x202, 0, x, y); time.sleep(.6)
def shifted(vk):
    k = C.windll.kernel32; me, it = k.GetCurrentThreadId(), u.GetWindowThreadProcessId(C.c_void_p(h), None); s = (C.c_ubyte * 256)(); u.AttachThreadInput(me, it, True); s[0x10] = 0x80; u.SetKeyboardState(s); time.sleep(.05); d.key("Kelp", vk); time.sleep(.2); s[0x10] = 0; u.SetKeyboardState(s); u.AttachThreadInput(me, it, False); time.sleep(.4)
def move(l, a, b): l = l[:]; l.insert(b, l.pop(a)); return l
cli("open"); time.sleep(1); where = d.rect(h); ok("open", where[3] - where[1] > 250, where); shot("start"); want = FIRST
ok("starts in the usual order", order() in (None, FIRST), order())
drag(0, 3, "moving"); want = move(want, 0, 3); ok("first to fourth", order() == want, order()); shot("after"); ok("the island stayed where it was", d.rect(h) == where, d.rect(h))
drag(5, 0); want = move(want, 5, 0); ok("last to first", order() == want, order())
drag(2, 9); want = move(want, 2, 5); ok("past the end stops at the end", order() == want, order())
was = order(); click(1); ok("a click does not move anything", order() == was); shot("clicked")
x, y = at(2); post(0x200, 0, x, y); post(0x201, 1, x, y); post(0x200, 1, x + 4, y); time.sleep(.05); post(0x202, 0, x + 4, y); time.sleep(.5); ok("a shaky click does not either", order() == was)
click(1); shifted(0x27); want = move(want, 1, 2); ok("Shift and an arrow key move it too", order() == want, order()); shifted(0x25); want = move(want, 2, 1); ok("and back", order() == want, order())
(x0, y0), (x1, _) = at(0), at(2); post(0x200, 0, x0, y0); post(0x201, 1, x0, y0)
for i in range(13): post(0x200, 1, x0 + (x1 - x0) * i / 12, y0); time.sleep(.02)
d.key("Kelp", 0x1B); time.sleep(.6); post(0x202, 0, x1, y0); want = move(want, 0, 2); ok("closing with a tab in the hand keeps it", order() == want, order())
cli("quit"); time.sleep(1.2); ok("quits", not d.alive()); d.run(R + "/KelpApp.exe", env=env); h = d.win("Kelp"); time.sleep(1.2); cli("open"); time.sleep(1); shot("again"); ok("still in order after a restart", order() == want, order())
cli("settings"); time.sleep(.8); d.shot("Kelp settings", OUT + "/settings.png"); print("settings page in", OUT); cli("quit"); time.sleep(1.2); d.alive() and d.stop(); print("bad:", bad); sys.exit(bool(bad))
