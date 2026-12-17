//! Where Kelp goes online: for lyrics and weather, both off until turned on, for widgets that say so, and for new widgets when asked.
use crate::{bus::{Bus, Event, Weather}, sys};
use serde_json::Value;
use std::ffi::c_void;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::*;

struct H(*mut c_void);
impl Drop for H { fn drop(&mut self) { if !self.0.is_null() { unsafe { let _ = WinHttpCloseHandle(self.0); } } } }
/// A plain HTTPS GET. Returns the status and at most 2 MB.
fn get(host: &str, path: &str) -> Option<(u32, Vec<u8>)> {
    unsafe {
        let s = H(WinHttpOpen(w!("Kelp/0.1"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0)); if s.0.is_null() { return None; } let _ = WinHttpSetTimeouts(s.0, 8000, 8000, 8000, 15000);
        let c = H(WinHttpConnect(s.0, &HSTRING::from(host), 443, 0)); if c.0.is_null() { return None; }
        let r = H(WinHttpOpenRequest(c.0, w!("GET"), &HSTRING::from(path), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE)); if r.0.is_null() { return None; }
        WinHttpSendRequest(r.0, None, None, 0, 0, 0).ok()?; WinHttpReceiveResponse(r.0, std::ptr::null_mut()).ok()?;
        let (mut code, mut n) = (0u32, 4u32); WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut code as *mut _ as _), &mut n, std::ptr::null_mut()).ok()?;
        let mut out = vec![]; let mut b = [0u8; 16384]; loop { let mut got = 0; WinHttpReadData(r.0, b.as_mut_ptr() as _, b.len() as u32, &mut got).ok()?; if got == 0 || out.len() > 2 << 20 { break; } out.extend(&b[..got as usize]); } Some((code, out))
    }
}
fn safe(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
fn json(host: &str, path: &str) -> Option<Value> { let (c, b) = get(host, path)?; (c == 200).then(|| serde_json::from_slice(&b).ok()).flatten() }
/// What a widget asked for: JSON, or plain text as it is.
pub fn page(url: &str) -> Option<Value> { let r = url.strip_prefix("https://")?; let (host, path) = r.find(['/', '?']).map_or((r, "/".to_string()), |i| (&r[..i], if r[i..].starts_with('?') { format!("/{}", &r[i..]) } else { r[i..].into() })); let (c, b) = get(host, &path)?; if c != 200 { return None; } serde_json::from_slice(&b).ok().or_else(|| (b.len() < 65_536).then(|| Value::String(String::from_utf8_lossy(&b).trim().to_string()))) }
fn task(f: impl FnOnce() + Send + 'static) { let _ = std::thread::Builder::new().name("net".into()).stack_size(512 * 1024).spawn(f); }

/// Looks in Kelp's own folder first. A song without timed words is remembered too, so it is asked about once.
pub fn lyrics(bus: &Bus, key: String, title: String, artist: String, len: i64) {
    let bus = bus.clone(); let file = format!("lyrics/{:016x}.lrc", kelp_ui::gfx::key((&title, &artist)));
    task(move || { let text = sys::read(&file).map(|b| String::from_utf8_lossy(&b).into_owned()).or_else(|| {
        let mut q = format!("/api/get?track_name={}&artist_name={}", safe(&title), safe(&artist)); if len > 30_000 { q += &format!("&duration={}", len / 1000); }
        let (code, b) = get("lrclib.net", &q)?; let t = match code { 200 => serde_json::from_slice::<Value>(&b).ok()?["syncedLyrics"].as_str().unwrap_or("").to_string(), 404 => String::new(), _ => return None }; sys::write(&file, t.as_bytes()); Some(t) }).unwrap_or_default();
        bus.send(Event::Lyrics(key, kelp_core::lyrics::parse(&text))); });
}
pub fn city(bus: &Bus, name: String) { let bus = bus.clone(); task(move || { let r = json("geocoding-api.open-meteo.com", &format!("/v1/search?count=1&language=en&name={}", safe(&name))).and_then(|v| { let c = &v["results"][0]; let mut n = c["name"].as_str()?.to_string(); if let Some(k) = c["country"].as_str() { n += ", "; n += k; } Some((n, c["latitude"].as_f64()?, c["longitude"].as_f64()?)) }); bus.send(Event::City(r)); }); }
pub fn weather(bus: &Bus, at: (f64, f64), f: bool) { let bus = bus.clone(); task(move || { let q = format!("/v1/forecast?latitude={:.2}&longitude={:.2}&current=temperature_2m,weather_code,is_day&daily=temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=1{}", at.0, at.1, if f { "&temperature_unit=fahrenheit" } else { "" });
    if let Some(w) = json("api.open-meteo.com", &q).and_then(|v| { let n = |x: &Value| x.as_f64().map(|x| x as f32); Some(Weather { temp: n(&v["current"]["temperature_2m"])?, code: v["current"]["weather_code"].as_i64()? as i32, night: v["current"]["is_day"] == 0, high: n(&v["daily"]["temperature_2m_max"][0])?, low: n(&v["daily"]["temperature_2m_min"][0])? }) }) { bus.send(Event::Weather(w)); } }); }
/// Plain words for the weather codes of the World Meteorological Organization.
pub fn sky(code: i32) -> &'static str { match code { 0 => "Clear", 1 => "Mostly clear", 2 => "Some cloud", 3 => "Overcast", 45 | 48 => "Fog", 51..=57 => "Drizzle", 61..=67 | 80..=82 => "Rain", 71..=77 | 85 | 86 => "Snow", 95..=99 => "Thunderstorm", _ => "Weather" } }
#[cfg(test)]
mod tests { #[test] fn escapes() { assert_eq!(super::safe("Sigur Rós & co"), "Sigur%20R%C3%B3s%20%26%20co"); } }

/// Asks the real services. Run with `--ignored`.
#[cfg(test)]
mod live {
    use super::*;
    use crate::bus::Event;
    #[test]
    #[ignore]
    fn services_answer() {
        let (bus, rx) = Bus::new(); let next = || rx.recv_timeout(std::time::Duration::from_secs(20)).expect("no answer");
        city(&bus, "Monterey".into()); let Event::City(Some((n, a, b))) = next() else { panic!("no city") }; assert!(n.starts_with("Monterey"), "{n}"); weather(&bus, (a, b), false); let Event::Weather(w) = next() else { panic!("no weather") }; println!("{n}: {} degrees, {}", w.temp, sky(w.code)); assert!((-40.0..55.0).contains(&w.temp) && w.low <= w.high);
        lyrics(&bus, "k".into(), "Here Comes The Sun".into(), "The Beatles".into(), 185_000); let Event::Lyrics(k, l) = next() else { panic!("no lyrics") }; println!("{} lines", l.len()); assert!(k == "k" && l.len() > 10);
        city(&bus, "Qqzzxx".into()); assert!(matches!(next(), Event::City(None)));
    }
}
