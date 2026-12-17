//! Windows and the frame loop. A frame is drawn only when something moved, was touched, or asked to be woken.
//!
//! Two kinds of window: the island, a layered window whose transparent pixels let clicks through,
//! and ordinary windows with rounded corners that Kelp draws itself.
use crate::{access::Access, gfx::{save_png, Painter}, ui::{Cursor, Input, Key, Memory, Ui}};
use std::{cell::{Cell, RefCell}, time::{Duration, Instant}};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::{Dwm::*, Gdi::*};
use windows::Win32::System::{DataExchange::*, LibraryLoader::GetModuleHandleW, Memory::*, Ole::{OleInitialize, CF_UNICODETEXT}, Threading::*};
use windows::Win32::UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

pub type Name = &'static str;
pub struct Spec { pub title: &'static str, pub w: f32, pub h: f32, pub layered: bool, pub origin: (i32, i32), pub scale: f32, /** Height of the strip that moves the window. */ pub caption: f32, /** Covers exactly the place it is given, above everything. */ pub cover: bool }

pub trait App {
    /// Draws a window. For the island, returns the part that has anything in it: x, y, w, h.
    fn frame(&mut self, win: Name, ui: &mut Ui) -> (f32, f32, f32, f32);
    /// Every window message the widgets did not use.
    fn message(&mut self, _win: Name, _hwnd: HWND, _msg: u32, _wp: WPARAM, _lp: LPARAM) -> Option<isize> { None }
    /// Someone closed the window from outside, such as Alt+F4.
    fn closed(&mut self, _win: Name) {}
    fn still(&self) -> bool { false }
    fn any(&mut self) -> &mut dyn std::any::Any;
}

struct Win { name: Name, hwnd: HWND, p: Painter, i: Input, m: Memory, access: Access, spec: Spec, due: Option<Instant>, last: Instant, ran: bool, cursor: Cursor, shown: bool, area: (i32, i32, i32, i32), high: u16 }

thread_local! {
    static WINS: RefCell<Vec<Win>> = const { RefCell::new(vec![]) };
    static APP: RefCell<Option<Box<dyn App>>> = const { RefCell::new(None) };
    static HWNDS: RefCell<Vec<(Name, HWND)>> = const { RefCell::new(vec![]) };
    static LATER: RefCell<Vec<Box<dyn FnOnce()>>> = const { RefCell::new(vec![]) };
    static START: Cell<Option<Instant>> = const { Cell::new(None) };
}
/// Seconds since the program started.
pub fn time() -> f64 { START.with(|s| { if s.get().is_none() { s.set(Some(Instant::now())); } s.get().unwrap().elapsed().as_secs_f64() }) }
/// Runs `f` once nothing is being drawn. Anything that can send window messages must go through here.
pub fn defer(f: impl FnOnce() + 'static) { LATER.with(|l| l.borrow_mut().push(Box::new(f))); }
pub fn hwnd(name: Name) -> Option<HWND> { HWNDS.with(|h| h.borrow().iter().find(|x| x.0 == name).map(|x| x.1)) }
/// Something is being drawn right now, so the list of windows is in use.
fn busy() -> bool { WINS.with(|w| w.try_borrow_mut().is_err()) }
/// Asks for a new frame now.
pub fn wake(name: Name) { WINS.with(|w| { if let Ok(mut w) = w.try_borrow_mut() { if let Some(w) = w.iter_mut().find(|w| w.name == name) { w.due = Some(Instant::now()); } } else { defer(move || wake(name)); } }); }
pub fn with_app<R>(f: impl FnOnce(&mut dyn App) -> R) -> Option<R> { APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(|a| f(a.as_mut())))) }

pub fn init() { unsafe { let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); let _ = OleInitialize(None); time(); } }
/// The main screen: its edges in pixels, and its scale.
pub fn screen() -> (RECT, f32) { unsafe { let m = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY); (monitor(m), dpi(m)) } }
/// The same for the screen nearest to a point.
pub fn screen_at(x: i32, y: i32) -> (RECT, f32) { unsafe { let m = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST); (monitor(m), dpi(m)) } }
pub fn pointer() -> (i32, i32) { let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } (p.x, p.y) }
pub unsafe fn monitor(m: HMONITOR) -> RECT { let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }; let _ = GetMonitorInfoW(m, &mut i); i.rcMonitor }
unsafe fn dpi(m: HMONITOR) -> f32 { let (mut x, mut y) = (96, 96); let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y); x as f32 / 96.0 }

/// Opens a window, or brings it forward if it is already there.
pub fn open(name: Name, mut spec: Spec, show: bool) {
    if busy() { return defer(move || open(name, spec, show)); }
    if let Some(h) = hwnd(name) { unsafe { let _ = ShowWindow(h, SW_RESTORE); let _ = SetForegroundWindow(h); } return wake(name); }
    unsafe {
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap().into(); let class = w!("KelpWindow");
        let icon = LoadIconW(Some(inst), PCWSTR(1 as _)).unwrap_or_default();
        RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class, hIcon: icon, hIconSm: icon, ..Default::default() });
        let (ex, style) = if spec.layered { (WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, WS_POPUP) } else if spec.cover { (WS_EX_TOPMOST | WS_EX_TOOLWINDOW, WS_POPUP) } else { (WS_EX_APPWINDOW, WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN) };
        if !spec.layered && !spec.cover { let (r, k) = screen(); spec.scale = k; spec.origin = ((r.left + r.right - (spec.w * k) as i32) / 2, (r.top + r.bottom - (spec.h * k) as i32) / 2); }
        let (pw, ph) = ((spec.w * spec.scale).ceil() as i32, (spec.h * spec.scale).ceil() as i32);
        let Ok(h) = CreateWindowExW(ex, class, &HSTRING::from(spec.title), style, spec.origin.0, spec.origin.1, pw, ph, None, None, Some(inst), None) else { return };
        if !spec.layered && !spec.cover { let round = DWMWCP_ROUND; let _ = DwmSetWindowAttribute(h, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as _, 4); }
        let Ok(p) = Painter::new(spec.w, spec.h, spec.scale) else { let _ = DestroyWindow(h); return };
        HWNDS.with(|w| w.borrow_mut().push((name, h)));
        WINS.with(|w| w.borrow_mut().push(Win { name, hwnd: h, p, i: Input::default(), m: Memory::default(), access: Access::new(h), spec, due: Some(Instant::now()), last: Instant::now(), ran: false, cursor: Cursor::Arrow, shown: show, area: (0, 0, 0, 0), high: 0 }));
        if show { tick(); let layered = WINS.with(|w| w.borrow().iter().any(|w| w.name == name && w.spec.layered)); let _ = ShowWindow(h, if layered { SW_SHOWNOACTIVATE } else { SW_SHOW }); if !layered { let _ = SetForegroundWindow(h); } }
    }
}
pub fn close(name: Name) {
    if busy() { return defer(move || close(name)); }
    let Some(h) = hwnd(name) else { return };
    HWNDS.with(|w| w.borrow_mut().retain(|x| x.0 != name)); let gone = WINS.with(|w| { let mut w = w.borrow_mut(); w.iter().position(|x| x.name == name).map(|i| w.remove(i)) });
    unsafe { let _ = DestroyWindow(h); } drop(gone);
}
pub fn show(name: Name, on: bool) {
    if busy() { return defer(move || show(name, on)); }
    let Some(h) = hwnd(name) else { return }; WINS.with(|w| { if let Some(w) = w.borrow_mut().iter_mut().find(|w| w.name == name) { w.shown = on; w.due = Some(Instant::now()); w.ran = false; } });
    unsafe { let _ = ShowWindow(h, if on { SW_SHOWNOACTIVATE } else { SW_HIDE }); }
}
/// Moves the island to another place or scale.
pub fn place(name: Name, origin: (i32, i32), scale: f32) {
    if busy() { return defer(move || place(name, origin, scale)); }
    WINS.with(|w| if let Some(w) = w.borrow_mut().iter_mut().find(|w| w.name == name) { w.spec.origin = origin; if w.spec.scale != scale { w.spec.scale = scale; if let Ok(p) = Painter::new(w.spec.w, w.spec.h, scale) { w.p = p; } } w.area = (0, 0, 0, 0); w.due = Some(Instant::now()); });
}

pub fn run(app: Box<dyn App>, start: impl FnOnce()) {
    APP.with(|a| *a.borrow_mut() = Some(app)); start(); flush();
    unsafe {
        // The normal timer rounds to 16 ms, which makes slow animation stutter.
        let timer = CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0).ok(); let mut msg = MSG::default();
        loop {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() { if msg.message == WM_QUIT { return; } let _ = TranslateMessage(&msg); DispatchMessageW(&msg); }
            match tick() {
                Some(d) if d < Duration::from_millis(1) => if DwmFlush().is_err() { std::thread::sleep(Duration::from_millis(7)) },
                Some(d) => { let hs = timer.filter(|t| { let at = -((d.as_micros() * 10) as i64); SetWaitableTimer(*t, &at, 0, None, None, false).is_ok() }); match hs { Some(t) => MsgWaitForMultipleObjectsEx(Some(&[t]), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE), None => MsgWaitForMultipleObjectsEx(None, d.as_millis() as u32, QS_ALLINPUT, MWMO_INPUTAVAILABLE) }; }
                None => { MsgWaitForMultipleObjectsEx(None, INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE); }
            }
        }
    }
}
fn flush() { loop { let l = LATER.with(|l| std::mem::take(&mut *l.borrow_mut())); if l.is_empty() { return; } for f in l { f(); } } }

/// Draws every window that is due. Returns how long until the next one, if any.
pub fn tick() -> Option<Duration> {
    APP.with(|a| WINS.with(|w| {
        let (Ok(mut a), Ok(mut wins)) = (a.try_borrow_mut(), w.try_borrow_mut()) else { return }; let Some(app) = a.as_mut() else { return };
        for w in wins.iter_mut() {
            let now = Instant::now(); if !w.shown || w.due.is_none_or(|d| d > now + Duration::from_micros(300)) { continue; }
            // After a rest, start from one normal frame instead of jumping ahead.
            let dt = if w.ran { (now - w.last).as_secs_f32().min(0.05) } else { 1.0 / 120.0 }; w.last = now;
            w.access.take(&mut w.m);
            let still = app.still(); w.p.begin(if w.spec.layered { None } else { Some(crate::theme::FOAM) });
            let mut ui = Ui::new(&mut w.p, &mut w.i, &mut w.m, dt, time(), still); let area = app.frame(w.name, &mut ui); ui.finish();
            let (moving, next, cursor, at) = (ui.moving, ui.wake, ui.cursor, ui.origin); if let Some(o) = at { w.spec.origin = o; } w.cursor = cursor; w.i.next();
            if !w.p.end() { if let Ok(p) = Painter::new(w.spec.w, w.spec.h, w.spec.scale) { w.p = p; } w.due = Some(now); continue; }
            w.due = if moving { Some(now) } else { next.map(|s| now + Duration::from_secs_f32(s)) }; w.ran = w.due.is_some_and(|d| d < now + Duration::from_millis(60));
            unsafe { w.present(area); } w.access.update(&w.m, w.spec.title, w.spec.scale, (w.area.0, w.area.1));
        }
    }));
    flush();
    WINS.with(|w| w.try_borrow().ok().and_then(|w| w.iter().filter(|w| w.shown).filter_map(|w| w.due).min()).map(|d| d.saturating_duration_since(Instant::now())))
}

impl Win {
    unsafe fn present(&mut self, a: (f32, f32, f32, f32)) {
        if !self.spec.layered { let dc = GetDC(Some(self.hwnd)); let _ = BitBlt(dc, 0, 0, self.p.pw, self.p.ph, Some(self.p.dc()), 0, 0, SRCCOPY); ReleaseDC(Some(self.hwnd), dc); return; }
        let k = self.spec.scale; let (x, y) = (((a.0 * k).floor() as i32).clamp(0, self.p.pw - 1), ((a.1 * k).floor() as i32).clamp(0, self.p.ph - 1));
        let (w, h) = ((((a.0 + a.2) * k).ceil() as i32).min(self.p.pw) - x, (((a.1 + a.3) * k).ceil() as i32).min(self.p.ph) - y); if w <= 0 || h <= 0 { return; } self.area = (x, y, w, h);
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let _ = UpdateLayeredWindow(self.hwnd, None, Some(&POINT { x: self.spec.origin.0 + x, y: self.spec.origin.1 + y }), Some(&SIZE { cx: w, cy: h }), Some(self.p.dc()), Some(&POINT { x, y }), COLORREF(0), Some(&blend), ULW_ALPHA);
    }
    /// Client pixels to the units widgets use.
    fn at(&self, lp: LPARAM) -> (f32, f32) { let (x, y) = ((lp.0 & 0xFFFF) as i16 as i32, ((lp.0 >> 16) & 0xFFFF) as i16 as i32); ((x + self.area.0) as f32 / self.spec.scale, (y + self.area.1) as f32 / self.spec.scale) }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let mut used = None; let mut name = None; let mut tree = None;
    WINS.with(|wins| {
        let Ok(mut wins) = wins.try_borrow_mut() else { return }; let Some(w) = wins.iter_mut().find(|w| w.hwnd == hwnd) else { return }; name = Some(w.name);
        let mut touched = true;
        match msg {
            WM_MOUSEMOVE => { if w.i.mouse.is_none() { let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 }; let _ = TrackMouseEvent(&mut t); } w.i.mouse = Some(w.at(lp)); }
            WM_MOUSELEAVE => if !w.i.down { w.i.mouse = None; },
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => { w.i.mouse = Some(w.at(lp)); w.i.down = true; w.i.pressed = true; w.i.double = msg == WM_LBUTTONDBLCLK; w.i.shift = GetKeyState(VK_SHIFT.0 as i32) < 0; SetCapture(hwnd); }
            WM_LBUTTONUP => { w.i.mouse = Some(w.at(lp)); w.i.down = false; w.i.released = true; let _ = ReleaseCapture(); }
            WM_CAPTURECHANGED => { if w.i.down { w.i.down = false; w.i.mouse = None; } }
            WM_RBUTTONUP => { w.i.mouse = Some(w.at(lp)); w.i.right = true; }
            WM_MOUSEWHEEL => w.i.wheel += ((wp.0 >> 16) & 0xFFFF) as i16 as f32 / 120.0,
            WM_KEYDOWN => {
                let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0; let shift = GetKeyState(VK_SHIFT.0 as i32) < 0; w.i.shift = shift; let k = VIRTUAL_KEY(wp.0 as u16);
                let k = match k { VK_RETURN => Key::Enter, VK_SPACE => Key::Space, VK_ESCAPE => Key::Escape, VK_TAB => if shift { Key::BackTab } else { Key::Tab }, VK_LEFT => Key::Left, VK_RIGHT => Key::Right, VK_UP => Key::Up, VK_DOWN => Key::Down, VK_HOME => Key::Home, VK_END => Key::End, VK_PRIOR => Key::PageUp, VK_NEXT => Key::PageDown, VK_BACK => Key::Backspace, VK_DELETE => Key::Delete, VIRTUAL_KEY(c) if ctrl && (0x30..0x5B).contains(&c) => Key::Ctrl(c as u8 as char), _ => return };
                // Holding Enter or Space must not press a button over and over.
                if lp.0 & (1 << 30) != 0 && matches!(k, Key::Enter | Key::Space) { return; } w.i.keys.push(k);
            }
            WM_CHAR => {
                let c = wp.0 as u16; if (0xD800..0xDC00).contains(&c) { w.high = c; return; }
                let t = if (0xDC00..0xE000).contains(&c) { String::from_utf16_lossy(&[std::mem::take(&mut w.high), c]) } else { char::from_u32(c as u32).filter(|c| !c.is_control()).map(String::from).unwrap_or_default() }; w.i.text.push_str(&t);
            }
            WM_SETCURSOR if (lp.0 & 0xFFFF) as u32 == HTCLIENT => { let c = match w.cursor { Cursor::Arrow => IDC_ARROW, Cursor::Hand => IDC_HAND, Cursor::Text => IDC_IBEAM, Cursor::Grab => IDC_SIZEALL, Cursor::Cross => IDC_CROSS }; SetCursor(LoadCursorW(None, c).ok()); used = Some(1); return; }
            WM_MOUSEACTIVATE if w.spec.layered => { used = Some(MA_NOACTIVATE as isize); return; }
            WM_NCHITTEST if !w.spec.layered => {
                let mut pt = POINT { x: (lp.0 & 0xFFFF) as i16 as i32, y: ((lp.0 >> 16) & 0xFFFF) as i16 as i32 }; let _ = ScreenToClient(hwnd, &mut pt); let (x, y) = (pt.x as f32 / w.spec.scale, pt.y as f32 / w.spec.scale);
                let free = y < w.spec.caption && !w.m.nodes.iter().any(|n| x >= n.rect.0 - 6.0 && y >= n.rect.1 - 6.0 && x < n.rect.0 + n.rect.2 + 6.0 && y < n.rect.1 + n.rect.3 + 6.0); used = Some(if free { HTCAPTION } else { HTCLIENT } as isize); return;
            }
            WM_PAINT if !w.spec.layered => { let mut ps = PAINTSTRUCT::default(); let dc = BeginPaint(hwnd, &mut ps); let _ = BitBlt(dc, 0, 0, w.p.pw, w.p.ph, Some(w.p.dc()), 0, 0, SRCCOPY); let _ = EndPaint(hwnd, &ps); used = Some(0); return; }
            WM_ERASEBKGND => { used = Some(1); return; }
            WM_DPICHANGED if !w.spec.layered => {
                let k = (wp.0 & 0xFFFF) as f32 / 96.0; w.spec.scale = k; if let Ok(p) = Painter::new(w.spec.w, w.spec.h, k) { w.p = p; } let r = *(lp.0 as *const RECT); let (pw, ph) = (w.p.pw, w.p.ph);
                defer(move || { let _ = SetWindowPos(hwnd, None, r.left, r.top, pw, ph, SWP_NOZORDER | SWP_NOACTIVATE); }); used = Some(0);
            }
            WM_GETOBJECT => { tree = w.access.object(wp, lp, &w.m, w.spec.title, w.spec.scale, (w.area.0, w.area.1)); return; }
            crate::access::ASKED => {}
            WM_SETFOCUS | WM_KILLFOCUS => { w.access.focus(msg == WM_SETFOCUS); if msg == WM_KILLFOCUS { w.m.ring = false; } }
            _ => touched = false,
        }
        if touched { w.due = Some(Instant::now()); }
    });
    // Windows may call back into this window here, so nothing may be borrowed.
    if let Some(t) = tree { return LRESULT(t()); } if let Some(u) = used { return LRESULT(u); }
    match msg {
        // Windows runs its own loop while a window is dragged. Keep drawing inside it.
        WM_ENTERSIZEMOVE => { SetTimer(Some(hwnd), 77, 10, None); }
        WM_EXITSIZEMOVE => { let _ = KillTimer(Some(hwnd), 77); }
        WM_TIMER if wp.0 == 77 => { tick(); return LRESULT(0); }
        WM_CLOSE => { if let Some(n) = name { defer(move || { with_app(|a| a.closed(n)); }); } return LRESULT(0); }
        _ => {}
    }
    if let Some(n) = name { if let Some(Some(r)) = with_app(|a| a.message(n, hwnd, msg, wp, lp)) { return LRESULT(r); } }
    DefWindowProcW(hwnd, msg, wp, lp)
}

pub fn quit() { defer(|| unsafe { PostQuitMessage(0) }); }
/// The last thing a program does. Ending here, once the windows are gone, keeps Direct2D and COM from being taken apart while Windows unloads them.
pub fn end() -> ! {
    for n in HWNDS.with(|h| h.borrow().iter().map(|x| x.0).collect::<Vec<_>>()) { close(n); } let _ = APP.with(|a| a.borrow_mut().take().map(std::mem::forget));
    unsafe { let _ = TerminateProcess(GetCurrentProcess(), 0); } std::process::abort()
}

pub fn copy_text(s: &str) -> bool {
    unsafe {
        if OpenClipboard(hwnd_any()).is_err() { return false; } let _ = EmptyClipboard(); let u: Vec<u16> = s.encode_utf16().chain([0]).collect();
        let ok = (|| { let m = GlobalAlloc(GMEM_MOVEABLE, u.len() * 2).ok()?; let p = GlobalLock(m) as *mut u16; if p.is_null() { return None; } p.copy_from_nonoverlapping(u.as_ptr(), u.len()); let _ = GlobalUnlock(m); SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(m.0))).ok() })().is_some();
        let _ = CloseClipboard(); ok
    }
}
pub fn paste_text() -> Option<String> {
    unsafe {
        OpenClipboard(hwnd_any()).ok()?;
        let t = (|| { let h = GetClipboardData(CF_UNICODETEXT.0 as u32).ok()?; let g = HGLOBAL(h.0); let p = GlobalLock(g) as *const u16; if p.is_null() { return None; } let most = GlobalSize(g) / 2; let s = std::slice::from_raw_parts(p, most); let t = String::from_utf16_lossy(&s[..s.iter().position(|c| *c == 0).unwrap_or(most)]); let _ = GlobalUnlock(g); Some(t) })();
        let _ = CloseClipboard(); t
    }
}
fn hwnd_any() -> Option<HWND> { HWNDS.with(|h| h.borrow().first().map(|x| x.1)) }

/// Draws without a window, for tests: runs `script` on a steady clock and saves a picture for each entry that names a file.
pub fn rehearse(app: &mut dyn App, name: Name, w: f32, h: f32, scale: f32, back: Option<crate::theme::Colour>, script: &mut dyn FnMut(u32, &mut Input, &mut dyn App, &mut Memory) -> Option<Option<String>>) {
    let mut p = Painter::new(w, h, scale).unwrap(); let (mut i, mut m) = (Input::default(), Memory::default()); let mut n = 0;
    while let Some(out) = script(n, &mut i, app, &mut m) {
        p.begin(back); let mut ui = Ui::new(&mut p, &mut i, &mut m, 1.0 / 60.0, n as f64 / 60.0, app.still()); app.frame(name, &mut ui); ui.finish(); i.next(); p.end();
        if let Some(f) = out { save_png(&p.pixels(), &f).unwrap(); } n += 1;
    }
}
