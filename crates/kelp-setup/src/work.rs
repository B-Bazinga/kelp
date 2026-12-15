//! Putting Kelp on this PC and taking it off again. Everything stays inside this Windows account, so no administrator is needed.
use kelp_core::agents::{self, Agent};
use std::{fs, os::windows::process::CommandExt, path::{Path, PathBuf}, time::{Duration, Instant}};
use windows::core::{w, Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::{Com::*, Diagnostics::ToolHelp::*, Registry::*, Threading::*};
use windows::Win32::UI::{Shell::*, WindowsAndMessaging::*};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const ENTRY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kelp");
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const FILES: [&str; 5] = ["Kelp.exe", "bin\\kelp.exe", "Uninstall.exe", "LICENSE.txt", "THIRD-PARTY.txt"];

#[derive(Clone, Debug)]
pub struct Plan { pub dir: PathBuf, pub desktop: bool, pub path: bool, pub purge: bool }
pub type Told = Result<(), String>;

fn known(id: &windows::core::GUID) -> Option<PathBuf> { unsafe { let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?; let s = p.to_string().ok(); CoTaskMemFree(Some(p.0 as _)); s.map(PathBuf::from) } }
pub fn usual() -> PathBuf { known(&FOLDERID_LocalAppData).unwrap_or_default().join("Programs").join("Kelp") }
/// Where Kelp is now, if it is installed, and its version.
pub fn found() -> Option<(PathBuf, String)> { let d = PathBuf::from(text(ENTRY, w!("InstallLocation"))?); d.join("Kelp.exe").exists().then(|| (d, text(ENTRY, w!("DisplayVersion")).unwrap_or_default())) }
pub fn data() -> PathBuf { std::env::var_os("KELP_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Kelp")) }

// ---------------------------------------------------------------- registry
fn raw(key: PCWSTR, name: PCWSTR) -> Option<(String, REG_VALUE_TYPE)> {
    unsafe {
        let mut n = 0; let mut t = REG_VALUE_TYPE(0); let f = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND; RegGetValueW(HKEY_CURRENT_USER, key, name, f, Some(&mut t), None, Some(&mut n)).ok().ok()?;
        let mut b = vec![0u16; n as usize / 2 + 1]; let mut n = b.len() as u32 * 2; RegGetValueW(HKEY_CURRENT_USER, key, name, f, None, Some(b.as_mut_ptr() as _), Some(&mut n)).ok().ok()?; Some((String::from_utf16_lossy(&b).trim_end_matches('\0').into(), t))
    }
}
fn text(key: PCWSTR, name: PCWSTR) -> Option<String> { raw(key, name).map(|r| r.0) }
fn set(key: PCWSTR, name: PCWSTR, v: &str, t: REG_VALUE_TYPE) -> Told { let h = HSTRING::from(v); unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key, name, t.0, Some(h.as_ptr() as _), (h.len() as u32 + 1) * 2) }.ok().map_err(|e| e.message()) }
fn number(key: PCWSTR, name: PCWSTR, v: u32) -> Told { unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key, name, REG_DWORD.0, Some(&v as *const _ as _), 4) }.ok().map_err(|e| e.message()) }

/// Adds or removes one folder in a PATH and leaves everything else in it exactly as it was.
fn path_with(old: &str, dir: &str, on: bool) -> String {
    let same = |p: &str| p.trim().trim_end_matches('\\').eq_ignore_ascii_case(dir.trim_end_matches('\\')); let has = old.split(';').any(same);
    if on { if has { old.into() } else if old.is_empty() || old.ends_with(';') { format!("{old}{dir}") } else { format!("{old};{dir}") } } else if has { old.split(';').filter(|p| !same(p)).collect::<Vec<_>>().join(";") } else { old.into() }
}
/// A PATH that exists but cannot be read is left alone, never replaced.
fn path(key: PCWSTR, dir: &Path, on: bool) -> Told {
    let there = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, w!("Path"), RRF_RT_ANY, None, None, None) } != ERROR_FILE_NOT_FOUND; let (old, t) = match raw(key, w!("Path")) { Some(r) => r, None if there => return Err("Windows would not read your PATH, so it was left alone. Turn off the terminal option and try again.".into()), None => (String::new(), REG_EXPAND_SZ) };
    let new = path_with(&old, &dir.to_string_lossy(), on); if new == old { return Ok(()); } set(key, w!("Path"), &new, t)?;
    unsafe { SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(w!("Environment").0 as isize), SMTO_ABORTIFHUNG, 1000, None); } Ok(())
}

// ---------------------------------------------------------------- shortcuts
fn links() -> [Option<PathBuf>; 2] { [known(&FOLDERID_Programs).map(|p| p.join("Kelp.lnk")), known(&FOLDERID_Desktop).map(|p| p.join("Kelp.lnk"))] }
fn link(at: &Path, to: &Path) -> windows::core::Result<()> {
    unsafe { let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?; l.SetPath(&HSTRING::from(to))?; l.SetWorkingDirectory(&HSTRING::from(to.parent().unwrap_or(to)))?; l.SetDescription(w!("Kelp, a small island at the top of your screen"))?; l.cast::<IPersistFile>()?.Save(&HSTRING::from(at), true) }
}
/// Where a shortcut leads, so that only Kelp's own are removed.
fn leads(at: &Path) -> Option<PathBuf> {
    unsafe { let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?; l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(at), STGM_READ).ok()?; let mut b = [0u16; 1024]; l.GetPath(&mut b, std::ptr::null_mut(), 0).ok()?; Some(String::from_utf16_lossy(&b).split('\0').next()?.into()) }
}

// ---------------------------------------------------------------- a running Kelp
/// Processes started from this exact file.
fn running(exe: &Path) -> Vec<HANDLE> {
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return vec![] }; let mut out = vec![]; let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() }; let mut ok = Process32FirstW(s, &mut e).is_ok(); let want = fs::canonicalize(exe).ok();
        while ok {
            let n = String::from_utf16_lossy(&e.szExeFile);
            if n.split('\0').next().is_some_and(|n| n.eq_ignore_ascii_case("Kelp.exe")) && e.th32ProcessID != std::process::id() {
                if let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, false, e.th32ProcessID) {
                    let mut b = [0u16; 1024]; let mut l = 1024; let p = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, windows::core::PWSTR(b.as_mut_ptr()), &mut l).ok().map(|_| PathBuf::from(String::from_utf16_lossy(&b[..l as usize])));
                    if want.is_some() && p.and_then(|p| fs::canonicalize(p).ok()) == want { out.push(h); } else { let _ = CloseHandle(h); }
                }
            }
            ok = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s); out
    }
}
/// Asks Kelp to close, so it can save, and only then insists.
fn close(dir: &Path) {
    let all = running(&dir.join("Kelp.exe")); if all.is_empty() { return; } if let Some(mut l) = kelp_link::call() { l.send("{\"command\":\"quit\"}"); l.read(); }
    let end = Instant::now() + Duration::from_secs(5);
    for h in all { unsafe { if WaitForSingleObject(h, end.saturating_duration_since(Instant::now()).as_millis() as u32) != WAIT_OBJECT_0 { let _ = TerminateProcess(h, 0); WaitForSingleObject(h, 2000); } let _ = CloseHandle(h); } }
}

// ---------------------------------------------------------------- install
fn put(dir: &Path, name: &str, b: &[u8]) -> Told {
    let to = dir.join(name); let say = |e: std::io::Error| format!("Windows would not write {}. {e}", to.display()); fs::create_dir_all(to.parent().unwrap_or(dir)).map_err(say)?; let new = to.with_extension("new"); fs::write(&new, b).map_err(say)?;
    if fs::rename(&new, &to).is_ok() { return Ok(()); }
    // A program in use cannot be replaced, but it can be moved aside.
    let old = to.with_extension(format!("{}.old", std::process::id())); fs::rename(&to, &old).and_then(|_| fs::rename(&new, &to)).map_err(|e| { let _ = fs::rename(&old, &to); let _ = fs::remove_file(&new); say(e) })?; let _ = fs::remove_file(&old); Ok(())
}
/// Clears away programs an earlier update had to move aside.
fn sweep(dir: &Path) {
    for d in [dir.to_path_buf(), dir.join("bin")] { let Ok(r) = fs::read_dir(d) else { continue }; for f in r.flatten() { let n = f.file_name().to_string_lossy().to_lowercase(); if n.ends_with(".old") && (n.starts_with("kelp.") || n.starts_with("uninstall.")) { let _ = fs::remove_file(f.path()); } } }
}

pub fn install(p: &Plan, files: &[(String, Vec<u8>)], me: &[u8], told: &dyn Fn(f32)) -> Told {
    if files.is_empty() { return Err("This setup file is damaged. Download it again.".into()); } if p.dir.is_relative() { return Err("Choose a full folder path.".into()); }
    told(0.05); if let Some((d, _)) = found() { close(&d); } close(&p.dir); told(0.3); sweep(&p.dir);
    for (i, (n, b)) in files.iter().enumerate() { if !FILES.contains(&n.as_str()) { return Err(format!("This setup file holds something unexpected: {n}")); } put(&p.dir, n, b)?; told(0.3 + 0.4 * (i + 1) as f32 / files.len() as f32); }
    put(&p.dir, "Uninstall.exe", me)?; told(0.8); let exe = p.dir.join("Kelp.exe"); let un = p.dir.join("Uninstall.exe");
    // The entry in Installed apps comes first, so that Kelp can be removed even if a later step fails.
    let size = files.iter().map(|f| f.1.len()).sum::<usize>() + me.len(); let s = |n, v: &str| set(ENTRY, n, v, REG_SZ); s(w!("DisplayName"), "Kelp")?; s(w!("DisplayVersion"), VERSION)?; s(w!("Publisher"), "Kelp contributors")?; s(w!("DisplayIcon"), &exe.to_string_lossy())?; s(w!("InstallLocation"), &p.dir.to_string_lossy())?;
    s(w!("UninstallString"), &format!("\"{}\" /uninstall", un.display()))?; s(w!("QuietUninstallString"), &format!("\"{}\" /uninstall /silent", un.display()))?; number(ENTRY, w!("EstimatedSize"), (size / 1024) as u32)?; number(ENTRY, w!("NoModify"), 1)?; number(ENTRY, w!("NoRepair"), 1)?; told(0.9);
    let [menu, desk] = links(); if let Some(m) = menu { link(&m, &exe).map_err(|e| format!("The Start menu shortcut could not be made. {}", e.message()))?; } if let Some(d) = desk.filter(|_| p.desktop) { let _ = link(&d, &exe); }
    if p.path { path(w!("Environment"), &p.dir.join("bin"), true)?; } told(1.0); Ok(())
}
pub fn launch(dir: &Path) { let _ = std::process::Command::new(dir.join("Kelp.exe")).current_dir(dir).spawn(); }

// ---------------------------------------------------------------- uninstall
/// Agents keep calling a helper that is gone unless their settings are put back.
fn unhook() {
    for a in [Agent::Claude, Agent::Codex, Agent::Gemini] {
        let f = agents::config(a); let Ok(s) = fs::read_to_string(&f) else { continue }; if !agents::connected(&s, a) { continue; }
        if let Ok(new) = agents::disconnect(&s, a) { let tmp = f.with_extension("json.kelp-tmp"); let _ = fs::write(&tmp, new).and_then(|_| fs::rename(&tmp, &f)); }
    }
}
/// Only the files Kelp makes, by name, so nothing else in that folder is ever touched.
fn forget() {
    let d = data(); for f in ["settings", "timers", "todos", "pouch"] { for e in ["json", "bin", "tmp"] { let _ = fs::remove_file(d.join(f).with_extension(e)); } }
    if let Ok(r) = fs::read_dir(d.join("clips")) { for f in r.flatten() { if f.path().extension().is_some_and(|e| e == "bin" || e == "tmp") { let _ = fs::remove_file(f.path()); } } } let _ = fs::remove_dir(d.join("clips")); let _ = fs::remove_dir(&d);
}

pub fn uninstall(p: &Plan, told: &dyn Fn(f32)) -> Told {
    // Only ever work on a folder that holds Kelp.
    if !p.dir.join("Kelp.exe").exists() && !p.dir.join("Uninstall.exe").exists() { return Err(format!("Kelp is not in {}.", p.dir.display())); }
    told(0.1); close(&p.dir); told(0.4); unhook(); told(0.5); let _ = path(w!("Environment"), &p.dir.join("bin"), false); let exe = p.dir.join("Kelp.exe");
    for l in links().into_iter().flatten() { if leads(&l).is_some_and(|t| t.to_string_lossy().eq_ignore_ascii_case(&exe.to_string_lossy())) { let _ = fs::remove_file(l); } }
    if text(RUN, w!("Kelp")).is_some_and(|r| r.to_lowercase().contains(&exe.to_string_lossy().to_lowercase())) { unsafe { let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Kelp")); } } told(0.6); sweep(&p.dir);
    let me = fs::canonicalize(std::env::current_exe().unwrap_or_default()).ok(); let mut left = vec![];
    for n in FILES {
        let f = p.dir.join(n); if !f.exists() || fs::canonicalize(&f).ok() == me { continue; }
        let mut gone = false; for _ in 0..10 { gone = fs::remove_file(&f).is_ok(); if gone { break; } std::thread::sleep(Duration::from_millis(150)); } if !gone { left.push(n); }
    }
    if !left.is_empty() { return Err(format!("{} is still in use. Close the programs that use it and try again.", left.join(" and "))); }
    told(0.8); let _ = fs::remove_dir(p.dir.join("bin")); if p.purge { forget(); }
    if text(ENTRY, w!("InstallLocation")).is_some_and(|d| d.eq_ignore_ascii_case(&p.dir.to_string_lossy())) { unsafe { let _ = RegDeleteTreeW(HKEY_CURRENT_USER, ENTRY); } } told(1.0); Ok(())
}
/// A running program cannot delete itself, so a short command does it just after this one closes.
pub fn vanish(dir: &Path) {
    let Ok(me) = std::env::current_exe() else { return }; if me.parent().and_then(|p| fs::canonicalize(p).ok()) != fs::canonicalize(dir).ok() { let _ = fs::remove_dir(dir); return; }
    let (me, dir) = (me.display().to_string(), dir.display().to_string()); if me.contains(['"', '%']) { return; }
    let _ = std::process::Command::new("cmd.exe").raw_arg(format!("/d /s /c \"ping -n 3 127.0.0.1 >nul & del /f /q \"{me}\" & rd \"{dir}\"\"")).current_dir(std::env::temp_dir()).creation_flags(0x0800_0000).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_keeps_the_rest() {
        let d = "C:\\K\\bin"; assert_eq!(path_with("", d, true), d); assert_eq!(path_with("%A%\\x;C:\\b", d, true), "%A%\\x;C:\\b;C:\\K\\bin"); assert_eq!(path_with("C:\\b;", d, true), "C:\\b;C:\\K\\bin"); assert_eq!(path_with("c:\\k\\BIN\\;C:\\b", d, true), "c:\\k\\BIN\\;C:\\b");
        assert_eq!(path_with("C:\\a;C:\\K\\bin\\;;C:\\b", d, false), "C:\\a;;C:\\b"); assert_eq!(path_with("C:\\a;C:\\K\\bin2", d, false), "C:\\a;C:\\K\\bin2");
    }
    /// Uses a key of its own, never the real PATH.
    #[test]
    fn path_keeps_its_kind() {
        let k = w!("Software\\KelpTest"); let d = Path::new("C:\\K\\bin"); set(k, w!("Path"), "%USERPROFILE%\\x", REG_EXPAND_SZ).unwrap(); path(k, d, true).unwrap(); assert_eq!(raw(k, w!("Path")).unwrap(), ("%USERPROFILE%\\x;C:\\K\\bin".into(), REG_EXPAND_SZ)); path(k, d, false).unwrap(); assert_eq!(raw(k, w!("Path")).unwrap(), ("%USERPROFILE%\\x".into(), REG_EXPAND_SZ));
        number(k, w!("Path"), 1).unwrap(); assert!(path(k, d, true).is_err()); unsafe { let _ = RegDeleteTreeW(HKEY_CURRENT_USER, k); }
    }
    #[test]
    fn replaces_a_file_in_place() { let d = std::env::temp_dir().join("kelp-put-test"); let _ = fs::remove_dir_all(&d); put(&d, "bin\\kelp.exe", b"one").unwrap(); put(&d, "bin\\kelp.exe", b"two").unwrap(); assert_eq!(fs::read(d.join("bin\\kelp.exe")).unwrap(), b"two"); assert_eq!(fs::read_dir(d.join("bin")).unwrap().count(), 1); let _ = fs::remove_dir_all(&d); }
}
