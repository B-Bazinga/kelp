//! The private line between Kelp and its helper: a named pipe that only this Windows account can open.
//! There is no network port, so nothing outside this account can reach it.
use std::{fs::File, io::{BufRead, BufReader, Read, Write}, os::windows::io::{AsRawHandle, FromRawHandle}, sync::Arc};
use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Security::{Authorization::*, *};
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::{Pipes::*, Threading::*};

const MOST: u64 = 4 << 20;
unsafe fn sid_of(p: HANDLE) -> Option<String> {
    let mut t = HANDLE::default(); OpenProcessToken(p, TOKEN_QUERY, &mut t).ok()?; let mut n = 0; let _ = GetTokenInformation(t, TokenUser, None, 0, &mut n); let mut b = vec![0u64; n as usize / 8 + 1];
    let r = GetTokenInformation(t, TokenUser, Some(b.as_mut_ptr() as _), n, &mut n); let _ = CloseHandle(t); r.ok()?; let mut s = PWSTR::null(); ConvertSidToStringSidW((*(b.as_ptr() as *const TOKEN_USER)).User.Sid, &mut s).ok()?; let o = s.to_string().ok(); let _ = LocalFree(Some(HLOCAL(s.0 as _))); o
}
fn me() -> String { unsafe { sid_of(GetCurrentProcess()) }.unwrap_or_default() }
/// Tests set `KELP_HOME`, and get a line of their own.
fn name() -> HSTRING { let t = std::env::var("KELP_HOME").map(|h| h.bytes().fold(5381u32, |a, b| a.wrapping_mul(33) ^ b as u32)).map(|h| format!("-{h:x}")).unwrap_or_default(); format!("\\\\.\\pipe\\kelp-{}{t}", me()).into() }

pub struct Line { f: BufReader<File> }
impl Line {
    fn new(h: HANDLE) -> Line { Line { f: BufReader::new(unsafe { File::from_raw_handle(h.0) }) } }
    pub fn send(&mut self, s: &str) -> bool { let f = self.f.get_mut(); f.write_all(s.as_bytes()).and_then(|_| f.write_all(b"\n")).and_then(|_| f.flush()).is_ok() }
    pub fn read(&mut self) -> Option<String> { let mut s = vec![]; let n = (&mut self.f).take(MOST).read_until(b'\n', &mut s).ok()?; (n > 0 && s.last() == Some(&b'\n')).then(|| String::from_utf8_lossy(&s[..n - 1]).into_owned()) }
    /// False once the other side has gone.
    pub fn alive(&self) -> bool { unsafe { PeekNamedPipe(HANDLE(self.f.get_ref().as_raw_handle()), None, 0, None, None, None).is_ok() } }
}

/// Calls Kelp. None when it is not running.
pub fn call() -> Option<Line> {
    unsafe {
        let n = name();
        for _ in 0..5 {
            match CreateFileW(&n, FILE_GENERIC_READ.0 | FILE_GENERIC_WRITE.0, FILE_SHARE_NONE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(SECURITY_SQOS_PRESENT.0 | SECURITY_IDENTIFICATION.0), None) {
                Ok(h) => {
                    // Make sure the one who answers is us, not another account that took the name first.
                    let mut pid = 0; let ok = GetNamedPipeServerProcessId(h, &mut pid).is_ok() && OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).is_ok_and(|p| { let s = sid_of(p); let _ = CloseHandle(p); s.is_some_and(|s| s == me()) });
                    if !ok { let _ = CloseHandle(h); return None; } return Some(Line::new(h));
                }
                Err(e) if e.code() == ERROR_PIPE_BUSY.to_hresult() => { let _ = WaitNamedPipeW(&n, 300); }
                Err(_) => return None,
            }
        }
        None
    }
}
/// Answers calls on background threads. False when another Kelp already holds the line.
pub fn serve(f: impl Fn(Line) + Send + Sync + 'static) -> bool {
    let Some(mut next) = (unsafe { open(true) }) else { return false }; let f = Arc::new(f);
    std::thread::Builder::new().name("line".into()).stack_size(128 * 1024).spawn(move || loop {
        unsafe {
            let h = HANDLE(next as _); let ok = ConnectNamedPipe(h, None).is_ok() || GetLastError() == ERROR_PIPE_CONNECTED; let l = Line::new(h); if ok { let f = f.clone(); let _ = std::thread::Builder::new().stack_size(256 * 1024).spawn(move || f(l)); }
            next = loop { match open(false) { Some(n) => break n, None => std::thread::sleep(std::time::Duration::from_millis(500)) } };
        }
    }).is_ok()
}
unsafe fn open(first: bool) -> Option<isize> {
    let mut sd = PSECURITY_DESCRIPTOR::default(); ConvertStringSecurityDescriptorToSecurityDescriptorW(&HSTRING::from(format!("D:P(A;;GA;;;{})", me())), 1, &mut sd, None).ok()?;
    let sa = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: sd.0, bInheritHandle: false.into() };
    let h = CreateNamedPipeW(&name(), PIPE_ACCESS_DUPLEX | if first { FILE_FLAG_FIRST_PIPE_INSTANCE } else { FILE_FLAGS_AND_ATTRIBUTES(0) }, PIPE_TYPE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, PIPE_UNLIMITED_INSTANCES, 65_536, 65_536, 0, Some(&sa)); let _ = LocalFree(Some(HLOCAL(sd.0)));
    (!h.is_invalid()).then_some(h.0 as isize)
}

#[cfg(test)]
mod tests {
    #[test]
    fn talks_both_ways() {
        std::env::set_var("KELP_HOME", format!("test-{}", std::process::id())); assert!(super::call().is_none());
        assert!(super::serve(|mut l| { let t = l.read().unwrap(); l.send(&format!("heard {t}")); while l.alive() { std::thread::sleep(std::time::Duration::from_millis(5)); } })); assert!(!super::serve(|_| {}), "only one Kelp");
        for i in 0..20 { let mut l = super::call().unwrap(); assert!(l.send(&format!("héllo {i}"))); assert_eq!(l.read().unwrap(), format!("heard héllo {i}")); }
    }
}
