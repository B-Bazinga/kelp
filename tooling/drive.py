"""Runs Kelp on a hidden desktop and clicks through it, without touching the visible screen, mouse or clipboard.
import drive; d = drive.Desk(exe, home); d.click("Kelp", x, y); d.shot("Kelp", "a.png"); d.stop()"""
import ctypes as C, ctypes.wintypes as W, os, time
from PIL import Image
u, k, g, ps = C.WinDLL("user32", use_last_error=True), C.WinDLL("kernel32", use_last_error=True), C.WinDLL("gdi32"), C.WinDLL("psapi")
P = C.c_void_p
class SI(C.Structure): _fields_ = [("cb", W.DWORD), ("r", W.LPWSTR), ("desk", W.LPWSTR), ("title", W.LPWSTR)] + [(n, W.DWORD) for n in "x y w h cw ch fa flags".split()] + [("show", W.WORD), ("r2", W.WORD), ("r3", P), ("i", P), ("o", P), ("e", P)]
class PI(C.Structure): _fields_ = [("p", P), ("t", P), ("pid", W.DWORD), ("tid", W.DWORD)]
class MEM(C.Structure): _fields_ = [("cb", W.DWORD), ("faults", W.DWORD)] + [(n, C.c_size_t) for n in "peak ws a b c d pagefile peakpf private".split()]
for f, r, a in [(u.CreateDesktopW, P, [W.LPCWSTR, P, P, W.DWORD, W.DWORD, P]), (u.SetThreadDesktop, W.BOOL, [P]), (k.CreateProcessW, W.BOOL, [W.LPCWSTR, W.LPWSTR, P, P, W.BOOL, W.DWORD, W.LPCWSTR, W.LPCWSTR, P, P]), (u.PostMessageW, W.BOOL, [P, W.UINT, C.c_size_t, C.c_ssize_t]), (u.FindWindowExW, P, [P, P, W.LPCWSTR, W.LPCWSTR]), (u.GetWindowThreadProcessId, W.DWORD, [P, P]), (u.GetWindowRect, W.BOOL, [P, P]), (u.PrintWindow, W.BOOL, [P, P, W.UINT]), (u.GetDC, P, [P]), (u.ReleaseDC, C.c_int, [P, P]), (g.CreateCompatibleDC, P, [P]), (g.CreateCompatibleBitmap, P, [P, C.c_int, C.c_int]), (g.SelectObject, P, [P, P]), (g.GetDIBits, C.c_int, [P, P, W.UINT, W.UINT, P, P, W.UINT]), (g.DeleteObject, W.BOOL, [P]), (g.DeleteDC, W.BOOL, [P]), (k.TerminateProcess, W.BOOL, [P, W.UINT]), (k.WaitForSingleObject, W.DWORD, [P, W.DWORD]), (k.GetProcessTimes, W.BOOL, [P] * 5), (ps.GetProcessMemoryInfo, W.BOOL, [P, P, W.DWORD]), (u.IsWindowVisible, W.BOOL, [P]), (u.GetDpiForSystem, W.UINT, []), (u.SetProcessDpiAwarenessContext, W.BOOL, [P])]: f.restype, f.argtypes = r, a
u.SetProcessDpiAwarenessContext(P(-4))

class Desk:
    def __init__(s, exe, home, args="", hidden=True, env=None):
        s.hidden, s.home = hidden, home
        if hidden: s.d = u.CreateDesktopW("KelpTest", None, None, 0, 0x1FF, None); assert s.d and u.SetThreadDesktop(s.d), C.get_last_error()
        s.k = u.GetDpiForSystem() / 96; s.run(exe, args, env)
    def run(s, exe, args="", env=None):
        e = dict(os.environ, KELP_HOME=s.home, **(env or {})); e.pop("CLAUDECODE", None); block = "".join(f"{a}={b}\0" for a, b in e.items()) + "\0"
        i, p = SI(), PI(); i.cb = C.sizeof(i); i.desk = "WinSta0\\KelpTest" if s.hidden else None; buf = C.create_unicode_buffer(block, len(block) + 1)
        assert k.CreateProcessW(exe, C.create_unicode_buffer(f'"{exe}" {args}'), None, None, False, 0x400, C.cast(buf, W.LPCWSTR), None, C.byref(i), C.byref(p)), C.get_last_error(); s.p, s.pid = p.p, p.pid
    def win(s, title, wait=6.0):
        t = time.time() + wait
        while True:
            h = None
            # Only its own window: somebody may have another Kelp open.
            while h := u.FindWindowExW(None, h, "KelpWindow", title):
                pid = W.DWORD(); u.GetWindowThreadProcessId(h, C.byref(pid))
                if pid.value == s.pid: return h
            if time.time() > t: return None
            time.sleep(0.05)
    def rect(s, h): r = W.RECT(); u.GetWindowRect(h, C.byref(r)); return r.left, r.top, r.right, r.bottom
    def at(s, title, x, y):
        h = s.win(title); r = s.rect(h)
        if title == "Kelp": x, y = x * s.k + s.mid - 410 * s.k - r[0], y * s.k - r[1]
        else: x, y = x * s.k, y * s.k
        return h, (int(y) & 0xFFFF) << 16 | int(x) & 0xFFFF
    def mouse(s, title, x, y, msg=0x200, wp=0): h, l = s.at(title, x, y); u.PostMessageW(h, msg, wp, l)
    def click(s, title, x, y, wait=0.35): h, l = s.at(title, x, y); u.PostMessageW(h, 0x200, 0, l); u.PostMessageW(h, 0x201, 1, l); time.sleep(0.04); h, l = s.at(title, x, y); u.PostMessageW(h, 0x202, 0, l); time.sleep(wait)
    def key(s, title, vk): h = s.win(title); u.PostMessageW(h, 0x100, vk, 1); u.PostMessageW(h, 0x101, vk, 1); time.sleep(0.1)
    def type(s, title, text):
        h = s.win(title)
        for c in text: u.PostMessageW(h, 0x102, ord(c), 1)
        time.sleep(0.15)
    def shot(s, title, file):
        h = s.win(title); a, b, c, d = s.rect(h); w, hh = c - a, d - b; dc = u.GetDC(None); m = g.CreateCompatibleDC(dc); bm = g.CreateCompatibleBitmap(dc, w, hh); old = g.SelectObject(m, bm); u.PrintWindow(h, m, 2)
        hd = (C.c_int32 * 10)(40, w, -hh, 1 | 32 << 16, 0, 0, 0, 0, 0, 0); buf = C.create_string_buffer(w * hh * 4); g.SelectObject(m, old); g.GetDIBits(m, bm, 0, hh, buf, C.byref(hd), 0); g.DeleteObject(bm); g.DeleteDC(m); u.ReleaseDC(None, dc)
        i = Image.frombuffer("RGBA", (w, hh), buf.raw, "raw", "BGRA", 0, 1).convert("RGB"); i.save(file); return i
    def alive(s): return k.WaitForSingleObject(s.p, 0) == 0x102
    def cpu(s): t = [C.c_uint64() for _ in range(4)]; k.GetProcessTimes(s.p, *[C.byref(x) for x in t]); return (t[2].value + t[3].value) / 1e7
    def mem(s): m = MEM(); m.cb = C.sizeof(m); ps.GetProcessMemoryInfo(s.p, C.byref(m), m.cb); return round(m.private / 1048576, 1), round(m.ws / 1048576, 1)
    def use(s, secs): a, t = s.cpu(), time.time(); time.sleep(secs); return round((s.cpu() - a) / (time.time() - t) / os.cpu_count() * 100, 3)
    def stop(s): k.TerminateProcess(s.p, 0)
