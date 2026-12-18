//! Lets a player play on when its window is closed. The window is hidden instead, and comes back when someone asks, when the music
//! has ended for good, or when Kelp quits. Nothing is put into other programs: a close button is noticed from the outside.
//! Alt+F4 still closes for real. Windows keeps that shortcut for itself, and Kelp does not listen to the keyboard.
use crate::{app::{Kelp, ISLAND}, bus::{Bus, Event}, island::Pose, notes::From, sys};
use kelp_ui::host;
use serde::{Deserialize, Serialize};
use std::sync::{atomic::{AtomicIsize, AtomicU32, Ordering::Relaxed}, Mutex};
use windows::Win32::Foundation::*;
use windows::Win32::System::{Com::{CoInitializeEx, COINIT_MULTITHREADED}, Threading::{GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL}};
use windows::Win32::UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*};

const FILE: &str = "hidden.json";

/// A window that plays on out of sight.
#[derive(Clone, Serialize, Deserialize)]
pub struct Kept { window: isize, pub app: String, /** Since when its player has not been heard of. */ #[serde(skip)] quiet: Option<f64>, /** When it was told to close. */ #[serde(skip)] closing: Option<f64> }
#[cfg(any(test, feature = "demo"))]
impl Kept { pub fn sample(app: &str) -> Kept { Kept { window: 0, app: app.into(), quiet: None, closing: None } } }
#[derive(Default)]
pub struct Keep { pub list: Vec<Kept>, /** A playing window can be seen right now. */ pub seen: bool, looked: f64, front: isize, apps: Vec<String> }

// ---------------------------------------------------------------- the close button
static APPS: Mutex<Vec<String>> = Mutex::new(vec![]);
static BUS: Mutex<Option<Bus>> = Mutex::new(None);
static HELD: AtomicIsize = AtomicIsize::new(0);
static THREAD: AtomicU32 = AtomicU32::new(0);
const ON: u32 = WM_APP + 1; const OFF: u32 = WM_APP + 2;

/// Watches the mouse only while there is something to keep. It runs apart from everything else, so that the pointer never waits for Kelp.
fn watch(on: bool, bus: &Bus) {
    let t = THREAD.load(Relaxed); if t != 0 { unsafe { let _ = PostThreadMessageW(t, if on { ON } else { OFF }, WPARAM(0), LPARAM(0)); } return; } if !on { return; }
    *BUS.lock().unwrap() = Some(bus.clone()); let (tx, rx) = std::sync::mpsc::channel();
    let ok = std::thread::Builder::new().name("close".into()).stack_size(128 * 1024).spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED); let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL); let mut m = MSG::default(); let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE); THREAD.store(GetCurrentThreadId(), Relaxed); let _ = tx.send(()); let mut hook: Option<HHOOK> = None;
        while GetMessageW(&mut m, None, 0, 0).as_bool() { match m.message { ON if hook.is_none() => { HELD.store(0, Relaxed); hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), None, 0).ok(); } OFF => if let Some(h) = hook.take() { let _ = UnhookWindowsHookEx(h); }, _ => {} } }
    }).is_ok(); if ok { let _ = rx.recv(); watch(true, bus); }
}
unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    let what = w.0 as u32;
    if code == HC_ACTION as i32 && what != WM_MOUSEMOVE {
        let p = (*(l.0 as *const MSLLHOOKSTRUCT)).pt;
        if what == WM_LBUTTONDOWN { let h = closes(p).map_or(0, |h| h.0 as isize); HELD.store(h, Relaxed); if h != 0 { return LRESULT(1); } }
        // Let go somewhere else, nothing happens, as with any close button.
        if what == WM_LBUTTONUP { let h = HELD.swap(0, Relaxed); if h != 0 { if closes(p).is_some_and(|x| x.0 as isize == h) { if let Some(b) = BUS.lock().unwrap().as_ref() { b.send(Event::Closing(h)); } } return LRESULT(1); } }
    } CallNextHookEx(None, code, w, l)
}
/// The playing window whose close button lies at this point.
unsafe fn closes(p: POINT) -> Option<HWND> {
    let at = WindowFromPoint(p); let h = GetAncestor(at, GA_ROOT); if h.is_invalid() || GetWindow(h, GW_OWNER).is_ok() { return None; }
    let app = APPS.lock().unwrap().iter().find(|a| sys::belongs(h, a)).cloned()?; on_close(h, at, p, &app).then_some(h)
}
/// Asks the window itself what lies there.
pub unsafe fn on_close(h: HWND, at: HWND, p: POINT, app: &str) -> bool {
    let l = LPARAM(((p.y as u16 as u32) << 16 | p.x as u16 as u32) as isize); let ask = |h: HWND| { let mut r = 0usize; (SendMessageTimeoutW(h, WM_NCHITTEST, WPARAM(0), l, SMTO_ABORTIFHUNG, 80, Some(&mut r)).0 != 0).then_some(r as u32) };
    let r = ask(h); if r == Some(HTCLOSE) || at != h && ask(at) == Some(HTCLOSE) { return true; }
    // Spotify draws its own buttons. The last one fills the corner.
    if !app.to_lowercase().contains("spotify") || r != Some(HTCLIENT) { return false; } let k = GetDpiForWindow(h) as f32 / 96.0; let mut b = RECT::default(); if GetClientRect(h, &mut b).is_err() { return false; } let mut c = p; let _ = windows::Win32::Graphics::Gdi::ScreenToClient(h, &mut c); c.x as f32 > b.right as f32 - 46.0 * k && (c.y as f32) < 32.0 * k
}
fn title(h: HWND) -> String { let mut b = [0u16; 512]; let n = unsafe { GetWindowTextW(h, &mut b) }; String::from_utf16_lossy(&b[..n as usize]) }

impl Kelp {
    /// Windows a crash left behind come back first.
    pub fn bring_back_lost(&mut self) {
        if self.demo { return; } let Some(v) = sys::read(FILE).and_then(|b| serde_json::from_slice::<Vec<Kept>>(&b).ok()) else { return };
        for k in v { let h = HWND(k.window as _); unsafe { if IsWindow(Some(h)).as_bool() && !IsWindowVisible(h).as_bool() && sys::belongs(h, &k.app) { let _ = ShowWindowAsync(h, SW_SHOWNA); } } } let _ = std::fs::remove_file(sys::home().join(FILE));
    }
    fn save_kept(&self) { if self.demo { return; } if self.keep.list.is_empty() { let _ = std::fs::remove_file(sys::home().join(FILE)); } else if let Ok(b) = serde_json::to_vec(&self.keep.list) { sys::write(FILE, &b); } }
    /// Looks whether there is a playing window that could be closed, and which hidden ones are still needed.
    pub fn mind(&mut self, t: f64) {
        if self.demo { return; } let mut apps: Vec<String> = if self.set.keep_playing && !self.full { self.players.iter().filter(|p| p.playing).map(|p| p.app.clone()).collect() } else { vec![] }; apps.sort();
        let front = unsafe { GetForegroundWindow() }; let moved = front.0 as isize != self.keep.front; let other = apps != self.keep.apps;
        if moved || other || t - self.keep.looked > 5.0 {
            self.keep.looked = t; self.keep.front = front.0 as isize; let was = self.keep.seen; self.keep.seen = apps.iter().any(|a| sys::windows_of(a).iter().any(|h| unsafe { !IsIconic(*h).as_bool() }));
            if other { *APPS.lock().unwrap() = apps.clone(); self.keep.apps = apps; } if was != self.keep.seen { watch(self.keep.seen, &self.bus); host::wake(ISLAND); }
        }
        if self.keep.list.is_empty() { return; } let n = self.keep.list.len(); let players = &self.players;
        self.keep.list.retain_mut(|k| { let h = HWND(k.window as _); unsafe {
            // Closed for good, or back by itself.
            if !IsWindow(Some(h)).as_bool() || IsWindowVisible(h).as_bool() { return false; }
            // It may have a question, such as a page that was not saved.
            if k.closing.is_some_and(|c| t - c > 3.0) { let _ = ShowWindowAsync(h, SW_SHOW); return false; }
            // Nothing left to control, so it goes back to the taskbar, where it can be found.
            if players.iter().any(|p| p.app == k.app) { k.quiet = None; } else if t - *k.quiet.get_or_insert(t) > 8.0 && k.closing.is_none() { let _ = ShowWindowAsync(h, SW_SHOWMINNOACTIVE); return false; } true
        } }); if n != self.keep.list.len() { self.save_kept(); host::wake(ISLAND); }
    }
    /// Someone closed this window. If it is the one that plays, it is hidden. Any other one closes as usual.
    pub fn closing(&mut self, w: isize) {
        let h = HWND(w as _); let Some(p) = self.players.iter().find(|p| p.playing && sys::belongs(h, &p.app)).cloned() else { return shut_window(h) };
        // With several browser windows, the one that shows the song is the one to keep.
        if !p.title.is_empty() && !title(h).contains(&p.title) && sys::windows_of(&p.app).iter().any(|o| *o != h && title(*o).contains(&p.title)) { return shut_window(h); }
        self.hide_window(h, &p.app); let name = p.app_name(); self.notify(From::Keep, format!("{name} plays on"), "Open Kelp to bring its window back", Pose::Wave, true, 0);
    }
    fn hide_window(&mut self, h: HWND, app: &str) { self.keep.list.retain(|k| k.window != h.0 as isize); self.keep.list.push(Kept { window: h.0 as isize, app: app.into(), quiet: None, closing: None }); self.save_kept(); unsafe { let _ = ShowWindowAsync(h, SW_HIDE); } self.keep.looked = -9.0; host::wake(ISLAND); }
    /// Hides the window of what plays now, from Kelp's own button.
    pub fn hide_player(&mut self) { let Some(p) = self.player().cloned() else { return }; let v = sys::windows_of(&p.app); let h = v.iter().find(|h| !p.title.is_empty() && title(**h).contains(&p.title)).or(v.first()).copied(); if let Some(h) = h { self.hide_window(h, &p.app); } }
    pub fn hidden(&self, app: &str) -> bool { self.keep.list.iter().any(|k| k.app == app && k.closing.is_none()) }
    /// Brings the hidden windows of a player back and in front.
    pub fn unhide(&mut self, app: &str) -> bool { let v: Vec<isize> = self.keep.list.iter().filter(|k| k.app == app).map(|k| k.window).collect(); self.keep.list.retain(|k| k.app != app); self.save_kept(); for w in &v { let h = HWND(*w as _); unsafe { let _ = ShowWindowAsync(h, SW_SHOW); let _ = SetForegroundWindow(h); } } !v.is_empty() }
    /// Really closes what was hidden.
    pub fn finish(&mut self, app: &str) { let t = host::time(); for k in self.keep.list.iter_mut().filter(|k| k.app == app) { k.closing = Some(t); shut_window(HWND(k.window as _)); } host::wake(ISLAND); }
    /// Before Kelp goes, every window has to be where its owner can reach it.
    pub fn let_all_go(&mut self) { for k in self.keep.list.drain(..) { unsafe { let _ = ShowWindowAsync(HWND(k.window as _), SW_SHOWNA); } } self.save_kept(); }
}
fn shut_window(h: HWND) { unsafe { let _ = PostMessageW(Some(h), WM_SYSCOMMAND, WPARAM(SC_CLOSE as usize), LPARAM(0)); } }
