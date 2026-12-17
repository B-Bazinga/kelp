//! Small conversations with Windows: files, power, microphone, tray, startup.
use std::{cell::RefCell, path::{Path, PathBuf}};
use windows::core::{w, BOOL, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Media::{Audio::{eCapture, eConsole, eRender, EDataFlow, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator, PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT}};
use windows::Win32::Security::Cryptography::*;
use windows::Win32::System::{Com::*, Power::*, ProcessStatus::*, Registry::*, SystemInformation::GetLocalTime, Threading::*};
use windows::Win32::UI::{Shell::{Common::COMDLG_FILTERSPEC, *}, WindowsAndMessaging::*};

// ---------------------------------------------------------------- files
/// Where Kelp keeps its things. `KELP_HOME` points somewhere else for tests.
pub fn home() -> PathBuf { std::env::var_os("KELP_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Kelp")) }
pub fn read(name: &str) -> Option<Vec<u8>> { std::fs::read(home().join(name)).ok() }
/// Writes to a spare file first, so a crash never leaves half a file.
pub fn write(name: &str, data: &[u8]) -> bool {
    let to = home().join(name); if let Some(d) = to.parent() { let _ = std::fs::create_dir_all(d); }
    let tmp = to.with_extension("tmp"); std::fs::write(&tmp, data).and_then(|_| std::fs::rename(&tmp, &to)).is_ok()
}

/// Encrypts so that only this Windows account can read it back.
pub fn lock(data: &[u8]) -> Option<Vec<u8>> { unsafe { crypt(data, |i, o| CryptProtectData(i, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, o)) } }
pub fn unlock(data: &[u8]) -> Option<Vec<u8>> { unsafe { crypt(data, |i, o| CryptUnprotectData(i, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, o)) } }
unsafe fn crypt(data: &[u8], f: impl Fn(*const CRYPT_INTEGER_BLOB, *mut CRYPT_INTEGER_BLOB) -> windows::core::Result<()>) -> Option<Vec<u8>> {
    let i = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as _ }; let mut o = CRYPT_INTEGER_BLOB::default(); f(&i, &mut o).ok()?;
    let v = std::slice::from_raw_parts(o.pbData, o.cbData as usize).to_vec(); let _ = LocalFree(Some(HLOCAL(o.pbData as _))); Some(v)
}

// ---------------------------------------------------------------- time
pub fn now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64) }
#[derive(Clone, Copy, Default)]
pub struct Local { pub y: u16, pub mo: u16, pub d: u16, pub wd: u16, pub h: u16, pub m: u16, pub s: u16, pub ms: u16 }
pub fn local() -> Local { let t = unsafe { GetLocalTime() }; Local { y: t.wYear, mo: t.wMonth, d: t.wDay, wd: t.wDayOfWeek, h: t.wHour, m: t.wMinute, s: t.wSecond, ms: t.wMilliseconds } }
impl Local {
    pub fn day_ms(&self) -> i64 { ((self.h as i64 * 60 + self.m as i64) * 60 + self.s as i64) * 1000 + self.ms as i64 }
    pub fn day(&self) -> i64 { self.y as i64 * 400 + self.mo as i64 * 32 + self.d as i64 }
    /// Follows the clock format chosen in Windows.
    pub fn clock(&self) -> String { if twelve() { format!("{}:{:02}", (self.h + 11) % 12 + 1, self.m) } else { format!("{}:{:02}", self.h, self.m) } }
    pub fn date(&self) -> String { const D: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"]; const M: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]; format!("{} {} {}", D[self.wd as usize % 7], self.d, M[(self.mo as usize + 11) % 12]) }
}
fn twelve() -> bool { thread_local!(static T: bool = text(HKEY_CURRENT_USER, w!("Control Panel\\International"), w!("sShortTime")).is_some_and(|s| s.contains('h'))); T.with(|t| *t) }

// ---------------------------------------------------------------- registry
pub fn text(root: HKEY, path: PCWSTR, name: PCWSTR) -> Option<String> { unsafe { let mut n = 0u32; RegGetValueW(root, path, name, RRF_RT_REG_SZ, None, None, Some(&mut n)).ok().ok()?; let mut b = vec![0u16; n as usize / 2]; RegGetValueW(root, path, name, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)).ok().ok()?; Some(String::from_utf16_lossy(&b).trim_end_matches('\0').to_string()) } }
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
pub fn starts_with_windows() -> bool { text(HKEY_CURRENT_USER, RUN, w!("Kelp")).is_some() }
pub fn start_with_windows(on: bool) {
    if hands_off() { return; }
    unsafe {
        if on { let v = HSTRING::from(format!("\"{}\" --quiet", std::env::current_exe().unwrap_or_default().display())); let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, w!("Kelp"), REG_SZ.0, Some(v.as_ptr() as _), (v.len() as u32 + 1) * 2); }
        else { let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Kelp")); }
    }
}

// ---------------------------------------------------------------- power and performance
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Power { pub percent: Option<u8>, pub plugged: bool, pub saver: bool }
pub fn power() -> Power { unsafe { let mut s = SYSTEM_POWER_STATUS::default(); if GetSystemPowerStatus(&mut s).is_err() { return Power { plugged: true, ..Default::default() }; } Power { percent: (s.BatteryFlag & 128 == 0 && s.BatteryLifePercent <= 100).then_some(s.BatteryLifePercent), plugged: s.ACLineStatus != 0, saver: s.SystemStatusFlag == 1 } } }
/// People who turned animations off in Windows get a still Kelp.
pub fn animations_on() -> bool { unsafe { let mut b = BOOL(1); let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut b as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); b.as_bool() } }

#[derive(Default)]
pub struct Usage { at: Option<(std::time::Instant, u64)>, pub mb: f32, pub cpu: f32 }
impl Usage {
    pub fn read(&mut self) {
        unsafe {
            let me = GetCurrentProcess(); let mut m = PROCESS_MEMORY_COUNTERS_EX2::default(); let n = size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
            if K32GetProcessMemoryInfo(me, &mut m as *mut _ as _, n).as_bool() { self.mb = m.PrivateWorkingSetSize as f32 / 1_048_576.0; }
            let (mut a, mut b, mut k, mut u) = Default::default(); if GetProcessTimes(me, &mut a, &mut b, &mut k, &mut u).is_err() { return; }
            let f = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64; let used = f(k) + f(u); let now = std::time::Instant::now(); let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
            if let Some((t, was)) = self.at { let s = (now - t).as_secs_f64(); if s < 0.9 { return; } self.cpu = ((used - was) as f64 / 1e7 / s / cores * 100.0) as f32; } self.at = Some((now, used));
        }
    }
    pub fn words(&self) -> (String, String) { (format!("Using {:.0} MB", self.mb.max(1.0)), format!("and {:.1}% CPU", self.cpu)) }
}

// ---------------------------------------------------------------- microphone
fn volume(d: EDataFlow) -> Option<IAudioEndpointVolume> { unsafe { let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?; e.GetDefaultAudioEndpoint(d, eConsole).ok()?.Activate(CLSCTX_ALL, None).ok() } }
/// None when there is no microphone.
pub fn mic_muted() -> Option<bool> { unsafe { volume(eCapture)?.GetMute().ok().map(|b| b.as_bool()) } }
/// Tests press every button, and must not change anything on this PC.
pub fn hands_off() -> bool { std::env::var_os("KELP_TEST_NO_MEDIA").is_some() }
pub fn mute_mic(on: bool) -> Option<bool> { if hands_off() { return Some(on); } unsafe { volume(eCapture)?.SetMute(on, std::ptr::null()).ok()?; mic_muted() } }

pub fn sound_muted() -> Option<bool> { unsafe { volume(eRender)?.GetMute().ok().map(|b| b.as_bool()) } }
pub fn mute_sound(on: bool) -> Option<bool> { if hands_off() { return Some(on); } unsafe { volume(eRender)?.SetMute(on, std::ptr::null()).ok()?; sound_muted() } }

/// How loud the whole PC is, 0 to 1.
pub fn loudness() -> Option<f32> { unsafe { volume(eRender)?.GetMasterVolumeLevelScalar().ok() } }
pub fn set_loudness(v: f32) { if hands_off() { return; } unsafe { if let Some(e) = volume(eRender) { let _ = e.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), std::ptr::null()); } } }

pub fn chime() { thread_local!(static WAV: &'static [u8] = Box::leak(kelp_core::sound::chime().into_boxed_slice())); WAV.with(|w| unsafe { let _ = PlaySoundW(PCWSTR(w.as_ptr() as _), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT); }) }

// ---------------------------------------------------------------- other windows
/// True while a game, video or presentation fills the main screen.
pub fn full_screen(ours: HWND) -> bool {
    unsafe {
        if SHQueryUserNotificationState().is_ok_and(|s| s == QUNS_RUNNING_D3D_FULL_SCREEN || s == QUNS_PRESENTATION_MODE) { return true; }
        let f = GetForegroundWindow(); if f.is_invalid() || f == ours || f == GetShellWindow() { return false; }
        let mut c = [0u16; 64]; let n = GetClassNameW(f, &mut c); if matches!(String::from_utf16_lossy(&c[..n as usize]).as_str(), "WorkerW" | "Progman" | "Windows.UI.Core.CoreWindow" | "XamlExplorerHostIslandWindow" | "Shell_TrayWnd") { return false; }
        let mut r = RECT::default(); let _ = GetWindowRect(f, &mut r); let s = kelp_ui::host::screen().0; let maximised = GetWindowLongW(f, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0;
        r.left <= s.left && r.top <= s.top && r.right >= s.right && r.bottom >= s.bottom && !maximised
    }
}
/// Brings the terminal of a hook forward: the window it named, or the first parent process that has one.
pub fn show_terminal(window: isize, pids: &[u32]) -> bool {
    unsafe {
        let h = HWND(window as _); let mut found = if window != 0 && IsWindowVisible(h).as_bool() { Some(h) } else { None };
        for pid in pids { if found.is_some() { break; } found = window_of(*pid); }
        let Some(h) = found else { return false }; if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); } SetForegroundWindow(h).as_bool()
    }
}
unsafe fn window_of(pid: u32) -> Option<HWND> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL { let s = &mut *(l.0 as *mut (u32, Option<HWND>)); let mut p = 0; GetWindowThreadProcessId(h, Some(&mut p)); if p == s.0 && IsWindowVisible(h).as_bool() && GetWindowTextLengthW(h) > 0 && GetWindow(h, GW_OWNER).is_err() { s.1 = Some(h); return false.into(); } true.into() }
    let mut s = (pid, None); let _ = EnumWindows(Some(each), LPARAM(&mut s as *mut _ as isize)); s.1
}
/// The name of the program a window belongs to, such as `KeePass.exe`.
pub fn program_of(h: HWND) -> Option<String> { let mut pid = 0; unsafe { GetWindowThreadProcessId(h, Some(&mut pid)); } program(pid) }
pub fn program(pid: u32) -> Option<String> { unsafe { let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?; let mut b = [0u16; 512]; let mut n = 512; let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n); let _ = CloseHandle(p); r.ok()?; Path::new(&String::from_utf16_lossy(&b[..n as usize])).file_name().map(|f| f.to_string_lossy().into_owned()) } }

/// Brings a music player forward, by the name Windows knows it under.
pub fn show_player(app: &str) -> bool {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL { let s = &mut *(l.0 as *mut (String, Option<HWND>)); if IsWindowVisible(h).as_bool() && GetWindowTextLengthW(h) > 0 && GetWindow(h, GW_OWNER).is_err() && program_of(h).is_some_and(|p| p.to_lowercase().trim_end_matches(".exe") == s.0) { s.1 = Some(h); return false.into(); } true.into() }
    let low = app.to_lowercase(); let stem = if low.contains("308046b0af4a39cb") { "firefox".into() } else { low.rsplit(['!', '\\', '/']).next().unwrap_or(&low).trim_end_matches(".exe").split('.').next().unwrap_or("").to_string() };
    let mut s = (stem, None); unsafe { let _ = EnumWindows(Some(each), LPARAM(&mut s as *mut _ as isize)); if let Some(h) = s.1 { if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); } return SetForegroundWindow(h).as_bool(); } }
    // Not on screen: it may be hidden in the tray. Starting it again brings it back.
    if app.contains('!') || !app.contains(['\\', '/']) { launch(&format!("shell:AppsFolder\\{app}")); } false
}
pub fn launch(what: &str) { if hands_off() { return; } let w = HSTRING::from(what); unsafe { ShellExecuteW(None, w!("open"), &w, None, None, SW_SHOWNORMAL); } }
pub fn reveal(f: &str) { if hands_off() { return; } unsafe { let p = ILCreateFromPathW(&HSTRING::from(f)); if !p.is_null() { let _ = SHOpenFolderAndSelectItems(p, None, 0); ILFree(Some(p)); } } }
pub fn pick_folder() -> Option<String> { if hands_off() { return None; } unsafe { let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?; d.SetOptions(d.GetOptions().ok()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?; d.Show(None).ok()?; path_of(&d.GetResult().ok()?) } }
pub fn pick_program() -> Option<String> { if hands_off() { return None; } unsafe { let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?; d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: w!("Programs"), pszSpec: w!("*.exe") }]).ok()?; d.Show(None).ok()?; path_of(&d.GetResult().ok()?) } }
unsafe fn path_of(i: &IShellItem) -> Option<String> { let p = i.GetDisplayName(SIGDN_FILESYSPATH).ok()?; let s = p.to_string().ok(); CoTaskMemFree(Some(p.0 as _)); s }

// ---------------------------------------------------------------- tray
pub const TRAY: u32 = WM_APP + 2;
thread_local!(static ICON: RefCell<Option<NOTIFYICONDATAW>> = const { RefCell::new(None) });
pub fn tray(h: HWND) {
    unsafe {
        let inst = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap_or_default();
        let mut d = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP, uCallbackMessage: TRAY, hIcon: LoadIconW(Some(inst.into()), PCWSTR(1 as _)).unwrap_or_default(), ..Default::default() };
        for (a, b) in d.szTip.iter_mut().zip("Kelp".encode_utf16()) { *a = b; } let _ = Shell_NotifyIconW(NIM_ADD, &d); ICON.with(|i| *i.borrow_mut() = Some(d));
    }
}
pub fn untray() { ICON.with(|i| if let Some(d) = i.borrow_mut().take() { unsafe { let _ = Shell_NotifyIconW(NIM_DELETE, &d); } }) }
/// Shows a menu at the pointer. Returns the position of the chosen line.
pub fn menu(h: HWND, items: &[(&str, bool)]) -> Option<usize> {
    unsafe {
        let m = CreatePopupMenu().ok()?; for (i, (t, on)) in items.iter().enumerate() { if t.is_empty() { let _ = AppendMenuW(m, MF_SEPARATOR, 0, None); } else { let _ = AppendMenuW(m, MF_STRING | if *on { MF_CHECKED } else { MENU_ITEM_FLAGS(0) }, i + 1, &HSTRING::from(*t)); } }
        let mut p = POINT::default(); let _ = GetCursorPos(&mut p); let _ = SetForegroundWindow(h); let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY, p.x, p.y, None, h, None); let _ = DestroyMenu(m); (r.0 > 0).then(|| r.0 as usize - 1)
    }
}
/// Time between frames for steady motion: whole steps of the screen's own rate, at 45 a second or a little more, so the pace stays even.
pub fn beat() -> f32 { static HZ: std::sync::OnceLock<f32> = std::sync::OnceLock::new(); pace(*HZ.get_or_init(|| unsafe { use windows::Win32::Graphics::Gdi::*; let d = GetDC(None); let n = GetDeviceCaps(Some(d), VREFRESH); ReleaseDC(None, d); if n > 1 { n as f32 } else { 60.0 } })) }
/// A quarter of a frame early, so a late wake-up does not miss its turn.
fn pace(hz: f32) -> f32 { ((hz / 45.0).floor().max(1.0) - 0.25) / hz }
#[cfg(test)]
mod tests { #[test] fn steady_pace_fits_the_screen() { for (hz, fps) in [(60.0, 60.0), (120.0, 60.0), (144.0, 48.0), (165.0, 55.0), (240.0, 48.0), (48.0, 48.0)] { let frames = (super::pace(hz) * hz).ceil(); assert_eq!(hz / frames, fps); } } }
