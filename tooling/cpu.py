"""Processor use of Kelp by cycles, which also catches bursts too short for Windows' own counter."""
import ctypes, sys, time, subprocess
from ctypes import wintypes as w
k=ctypes.WinDLL('kernel32',use_last_error=True); k.OpenProcess.restype=w.HANDLE; u=ctypes.windll.user32; u.FindWindowW.restype=w.HWND
pid=w.DWORD(); u.GetWindowThreadProcessId(w.HWND(u.FindWindowW("KelpWindow","Kelp")),ctypes.byref(pid)); h=w.HANDLE(k.OpenProcess(0x1000,False,pid.value))
def cyc(): c=ctypes.c_ulonglong(); assert k.QueryProcessCycleTime(h,ctypes.byref(c)); return c.value
def cpu():
    f=[ctypes.c_ulonglong() for _ in range(4)]; k.GetProcessTimes(h,*[ctypes.byref(x) for x in f]); return (f[2].value+f[3].value)/1e7
# cycles per second of this processor's counter: spin ourselves for a moment
me=w.HANDLE(-1); a=ctypes.c_ulonglong(); b=ctypes.c_ulonglong(); k.QueryThreadCycleTime(w.HANDLE(-2),ctypes.byref(a)); t=time.perf_counter()
while time.perf_counter()-t<.5: pass
k.QueryThreadCycleTime(w.HANDLE(-2),ctypes.byref(b)); hz=(b.value-a.value)/.5
s=float(sys.argv[1]); c,p,t=cyc(),cpu(),time.perf_counter(); time.sleep(s); d=time.perf_counter()-t
print(f"{sys.argv[2]:<28} cycles {(cyc()-c)/hz/d/16*100:.3f}%   Windows counter {(cpu()-p)/d/16*100:.3f}%   (counter {hz/1e9:.2f} GHz)")
