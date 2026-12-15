//! The files to install ride at the end of this program, compressed, followed by their length, a checksum and a mark.
use std::{fs, io::{self, Error}, path::Path};
const MARK: &[u8; 8] = b"KELPPACK";
type Files = Vec<(String, Vec<u8>)>;

fn sum(b: &[u8]) -> u32 { let mut c = !0u32; for x in b { c ^= *x as u32; for _ in 0..8 { c = if c & 1 != 0 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }; } } !c }
fn number(b: &[u8], i: usize) -> Option<usize> { Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize) }

pub fn squeeze(files: &Files) -> Vec<u8> {
    let mut raw = vec![]; for (n, b) in files { raw.extend((n.len() as u32).to_le_bytes()); raw.extend(n.as_bytes()); raw.extend((b.len() as u32).to_le_bytes()); raw.extend(b); }
    let z = miniz_oxide::deflate::compress_to_vec(&raw, 10); let (len, check) = (z.len() as u32, sum(&z)); let mut o = z; o.extend(len.to_le_bytes()); o.extend(check.to_le_bytes()); o.extend(MARK); o
}
/// Splits a setup program into its own bytes and the files it carries. No files means it carries none, or they are damaged.
pub fn split(exe: &[u8]) -> (&[u8], Option<Files>) {
    let n = exe.len(); if n < 16 || &exe[n - 8..] != MARK { return (exe, None); }
    let Some(len) = number(exe, n - 16).filter(|l| *l <= n - 16) else { return (exe, None) }; let own = &exe[..n - 16 - len]; let z = &exe[n - 16 - len..n - 16]; if number(exe, n - 12) != Some(sum(z) as usize) { return (own, None); }
    let Ok(raw) = miniz_oxide::inflate::decompress_to_vec_with_limit(z, 200 << 20) else { return (own, None) }; (own, read(&raw))
}
fn read(raw: &[u8]) -> Option<Files> {
    let mut v = vec![]; let mut i = 0;
    while i < raw.len() { let a = number(raw, i)?; let j = i + 4 + a; let name = String::from_utf8(raw.get(i + 4..j)?.to_vec()).ok()?; let b = number(raw, j)?; v.push((name, raw.get(j + 4..j + 4 + b)?.to_vec())); i = j + 4 + b; } Some(v)
}
/// `KelpSetup /pack out.exe Kelp.exe=path bin\kelp.exe=path`
pub fn pack(out: &str, files: &[String]) -> io::Result<()> {
    let me = fs::read(std::env::current_exe()?)?; let mut v = vec![]; for f in files { let (n, p) = f.split_once('=').ok_or(Error::other("use name=path"))?; v.push((n.to_string(), fs::read(p)?)); }
    let mut o = split(&me).0.to_vec(); o.extend(squeeze(&v)); if let Some(d) = Path::new(out).parent() { fs::create_dir_all(d)?; } fs::write(out, o)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carries_files_and_notices_damage() {
        let f = vec![("Kelp.exe".to_string(), vec![7u8; 5000]), ("bin\\kelp.exe".to_string(), vec![]), ("a.txt".into(), b"hi".to_vec())]; let mut exe = b"MZ program".to_vec(); exe.extend(squeeze(&f));
        assert_eq!(split(&exe), (&b"MZ program"[..], Some(f))); let mut bad = exe.clone(); bad[12] ^= 1; assert_eq!(split(&bad).1, None); assert_eq!(split(b"MZ"), (&b"MZ"[..], None));
        let n = exe.len(); let mut long = exe; long[n - 13] = 0xFF; assert_eq!(split(&long).1, None); assert_eq!(sum(b"123456789"), 0xCBF4_3926);
    }
}
