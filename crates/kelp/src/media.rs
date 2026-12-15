//! Music: what Windows says is playing, and the sound itself for the visualizers.
use crate::{bus::{Bus, Event}, sys};
use kelp_core::sound::{Meter, BANDS};
use std::{collections::HashMap, sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc::{channel, RecvTimeoutError, Sender}, Arc, Condvar, Mutex}, time::Duration};
use windows::core::Result;
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status};
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};
use windows::Win32::Media::{Audio::*, KernelStreaming::WAVE_FORMAT_EXTENSIBLE};
use windows::Win32::System::Com::*;

/// A cover, already made small, with the colour that stands out in it.
pub struct Art { pub id: u64, pub px: kelp_ui::Pixels, pub accent: Option<kelp_ui::theme::Colour> }
impl PartialEq for Art { fn eq(&self, o: &Art) -> bool { self.id == o.id } }
impl std::fmt::Debug for Art { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "Art {}", self.id) } }
fn art(b: Vec<u8>) -> Option<Arc<Art>> { let px = kelp_ui::gfx::decode(&b, 360)?; Some(Arc::new(Art { id: kelp_ui::gfx::key(&b), accent: px.accent(), px })) }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Player {
    pub app: String, pub title: String, pub artist: String, pub playing: bool, pub current: bool,
    /// Position and length in ms, and when the position was true.
    pub pos: i64, pub len: i64, pub at: i64, pub rate: f64,
    pub can_seek: bool, pub can_next: bool, pub can_prev: bool, pub art: Option<Arc<Art>>,
}
impl Player {
    pub fn now(&self, now: i64) -> i64 { let p = if self.playing { self.pos + ((now - self.at).max(0) as f64 * self.rate) as i64 } else { self.pos }; if self.len > 0 { p.clamp(0, self.len) } else { p.max(0) } }
    /// "Spotify" from `Spotify.exe` or `SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify`.
    pub fn app_name(&self) -> String { let a = self.app.rsplit('!').next().unwrap_or(&self.app); let a = a.rsplit(['\\', '/']).next().unwrap_or(a).trim_end_matches(".exe"); let a = a.split('_').next().unwrap_or(a); let a = a.rsplit('.').next().unwrap_or(a); match a { "308046B0AF4A39CB" => "Firefox".into(), "App" | "" => "Player".into(), a => { let mut c = a.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() } } }
}

pub enum Do { Toggle(String), Next(String), Prev(String), Seek(String, i64), Look }
#[derive(Clone)]
pub struct Media(Sender<Do>);
impl Media {
    pub fn send(&self, d: Do) { let _ = self.0.send(d); }
    pub fn start(bus: Bus) -> Media {
        let (tx, rx) = channel(); if std::env::var_os("KELP_TEST_NO_MEDIA").is_some() { return Media(tx); } let me = tx.clone();
        std::thread::Builder::new().name("media".into()).stack_size(256 * 1024).spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED); let Ok(m) = Manager::RequestAsync().and_then(|a| a.get()) else { return };
            let look = |tx: &Sender<Do>| { let tx = tx.clone(); move || { let _ = tx.send(Do::Look); Ok(()) } };
            let l = look(&me); let _ = m.SessionsChanged(&TypedEventHandler::new(move |_, _| l())); let l = look(&me); let _ = m.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| l()));
            let mut seen: Vec<(Session, [i64; 3])> = vec![]; let mut arts: HashMap<String, (String, Option<Arc<Art>>, u8)> = HashMap::new(); let mut last: Vec<Player> = vec![]; let mut clocks: HashMap<String, Clock> = HashMap::new(); let mut first = true; let mut again = false;
            loop {
                if !first { match rx.recv_timeout(Duration::from_millis(if again { 700 } else { 3_600_000 })) {
                    Ok(Do::Look) => {}
                    Ok(d) => { let (Do::Toggle(a) | Do::Next(a) | Do::Prev(a) | Do::Seek(a, _)) = &d else { continue }; if let Some((s, _)) = seen.iter().find(|(s, _)| s.SourceAppUserModelId().is_ok_and(|i| i == a.as_str())) { let r = match &d { Do::Toggle(_) => s.TryTogglePlayPauseAsync(), Do::Next(_) => s.TrySkipNextAsync(), Do::Prev(_) => s.TrySkipPreviousAsync(), Do::Seek(_, ms) => s.TryChangePlaybackPositionAsync(ms * 10_000 + s.GetTimelineProperties().and_then(|t| t.StartTime()).map_or(0, |t| t.Duration)), Do::Look => continue }; let ok = r.and_then(|r| r.get()).unwrap_or(false); if let (true, Do::Seek(_, ms), Some(c)) = (ok, &d, clocks.get_mut(a)) { c.pos = *ms; c.at = sys::now(); } } }
                    Err(RecvTimeoutError::Timeout) => {} Err(_) => return,
                } }
                // Players send several changes at once. Wait a moment and read them together.
                first = false; std::thread::sleep(Duration::from_millis(50)); let mut held = vec![]; while let Ok(d) = rx.try_recv() { if !matches!(d, Do::Look) { held.push(d); } } for d in held { let _ = me.send(d); }
                let list: Vec<Session> = m.GetSessions().map(|v| v.into_iter().collect()).unwrap_or_default();
                let same = list.len() == seen.len() && list.iter().zip(&seen).all(|(a, b)| a == &b.0);
                if !same {
                    for (s, t) in seen.drain(..) { let _ = s.RemoveMediaPropertiesChanged(t[0]); let _ = s.RemovePlaybackInfoChanged(t[1]); let _ = s.RemoveTimelinePropertiesChanged(t[2]); }
                    for s in &list { let (a, b, c) = (look(&me), look(&me), look(&me)); let t = [s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| a())).unwrap_or(0), s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| b())).unwrap_or(0), s.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| c())).unwrap_or(0)]; seen.push((s.clone(), t)); }
                }
                let cur = m.GetCurrentSession().ok().and_then(|s| s.SourceAppUserModelId().ok()).map(|s| s.to_string()).unwrap_or_default(); again = false;
                let now: Vec<Player> = list.iter().filter_map(|s| { let (mut p, thumb, told) = read(s).ok()?; if p.title.is_empty() { return None; } p.current = p.app == cur;
                    let k = format!("{}\n{}", p.title, p.artist); let a = arts.entry(p.app.clone()).or_default();
                    clocks.entry(p.app.clone()).or_default().fix(&mut p, &k, told);
                    // The cover often arrives a moment after the title.
                    if a.0 != k { *a = (k, None, 0); } if a.1.is_none() && a.2 < 4 { a.2 += 1; a.1 = thumb.and_then(|t| bytes(&t).ok()).and_then(art); again |= a.1.is_none(); }
                    p.art = a.1.clone(); Some(p) }).collect();
                if now != last { last = now.clone(); bus.send(Event::Media(now)); }
            }
        }).ok(); Media(tx)
    }
}
/// Some players say where they are only now and then, and not after a pause or a jump. This keeps count in between.
#[derive(Default)]
struct Clock { song: String, told: (i64, i64), pos: i64, at: i64, playing: bool }
impl Clock {
    fn fix(&mut self, p: &mut Player, song: &str, told: (i64, i64)) {
        if self.song != song || self.told != told { *self = Clock { song: song.into(), told, pos: p.pos, at: p.at, playing: p.playing }; return; }
        if self.playing != p.playing { let now = sys::now(); if self.playing { self.pos += ((now - self.at) as f64 * p.rate) as i64; } self.at = now; self.playing = p.playing; } p.pos = self.pos; p.at = self.at;
    }
}
fn read(s: &Session) -> Result<(Player, Option<IRandomAccessStreamReference>, (i64, i64))> {
    let p = s.TryGetMediaPropertiesAsync()?.get()?; let i = s.GetPlaybackInfo()?; let c = i.Controls()?; let t = s.GetTimelineProperties()?; let now = sys::now();
    // Windows counts from 1601 in 100 ns steps.
    let at = t.LastUpdatedTime().map_or(0, |d| d.UniversalTime / 10_000 - 11_644_473_600_000); let ms = |t: Result<windows::Foundation::TimeSpan>| t.map_or(0, |t| t.Duration / 10_000); let start = ms(t.StartTime());
    Ok((Player { app: s.SourceAppUserModelId()?.to_string(), title: p.Title()?.to_string(), artist: { let a = p.Artist()?.to_string(); if a.is_empty() { p.AlbumArtist()?.to_string() } else { a } }, playing: i.PlaybackStatus()? == Status::Playing, current: false,
        pos: ms(t.Position()) - start, len: (ms(t.EndTime()) - start).max(0), at: if at > now - 86_400_000 && at <= now { at } else { now }, rate: i.PlaybackRate().and_then(|r| r.Value()).unwrap_or(1.0), can_seek: c.IsPlaybackPositionEnabled().unwrap_or(false), can_next: c.IsNextEnabled().unwrap_or(false), can_prev: c.IsPreviousEnabled().unwrap_or(false), art: None }, p.Thumbnail().ok(), (ms(t.Position()), at)))
}
fn bytes(r: &IRandomAccessStreamReference) -> Result<Vec<u8>> { let s = r.OpenReadAsync()?.get()?; let n = s.Size()?.min(12_000_000) as u32; let d = DataReader::CreateDataReader(&s.GetInputStreamAt(0)?)?; let got = d.LoadAsync(n)?.get()?; let mut v = vec![0; got as usize]; d.ReadBytes(&mut v)?; Ok(v) }

// ---------------------------------------------------------------- the sound
struct Heard { meter: Meter, rate: f32, fresh: bool }
/// Listens to what the speakers play, only while something on screen moves with it. Nothing is stored or sent.
pub struct Ear { s: Arc<(Mutex<Heard>, AtomicBool, Condvar, Mutex<()>)> }
impl Ear {
    pub fn new() -> Ear {
        let s = Arc::new((Mutex::new(Heard { meter: Meter::default(), rate: 48_000.0, fresh: false }), AtomicBool::new(false), Condvar::new(), Mutex::new(()))); let t = s.clone();
        std::thread::Builder::new().name("ear".into()).stack_size(128 * 1024).spawn(move || { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } loop { { let mut g = t.3.lock().unwrap(); while !t.1.load(Relaxed) { g = t.2.wait(g).unwrap(); } } if unsafe { listen(&t.0, &t.1) }.is_err() { std::thread::sleep(Duration::from_secs(1)); } } }).ok(); Ear { s }
    }
    pub fn want(&self, on: bool) { if self.s.1.swap(on, Relaxed) != on && on { let _g = self.s.3.lock().unwrap(); self.s.2.notify_all(); } }
    pub fn bands(&self, dt: f32) -> [f32; BANDS] { let mut h = self.s.0.lock().unwrap(); let on = self.s.1.load(Relaxed) && h.fresh; if on { let r = h.rate; h.meter.read(r, dt); } else { h.meter.fade(dt); } h.meter.bands }
}
unsafe fn listen(out: &Mutex<Heard>, on: &AtomicBool) -> Result<()> {
    let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?; let d = e.GetDefaultAudioEndpoint(eRender, eConsole)?; let c: IAudioClient = d.Activate(CLSCTX_ALL, None)?; let f = c.GetMixFormat()?; let fmt = *f; let id = d.GetId()?.to_string().unwrap_or_default();
    let float = fmt.wFormatTag == 3 || (fmt.wFormatTag as u32 == WAVE_FORMAT_EXTENSIBLE && { let x = *(f as *const WAVEFORMATEXTENSIBLE); let s = x.SubFormat; s.data1 == 3 }); let (ch, bits) = (fmt.nChannels as usize, fmt.wBitsPerSample);
    let r = c.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 2_000_000, 0, f, None); CoTaskMemFree(Some(f as _)); r?; let cap: IAudioCaptureClient = c.GetService()?; c.Start()?; out.lock().unwrap().rate = fmt.nSamplesPerSec as f32; let mut quiet = 0; let mut n = 0u32;
    while on.load(Relaxed) {
        std::thread::sleep(Duration::from_millis(12)); let mut got = false; n += 1;
        // Follow the person to their headphones.
        if n % 160 == 0 && e.GetDefaultAudioEndpoint(eRender, eConsole).and_then(|d| d.GetId()).is_ok_and(|i| i.to_string().unwrap_or_default() != id) { break; }
        while cap.GetNextPacketSize()? > 0 {
            let (mut p, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0); cap.GetBuffer(&mut p, &mut frames, &mut flags, None, None)?; let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0; let mut h = out.lock().unwrap(); got = true;
            for i in 0..frames as usize { let mut v = 0.0; if !silent { for k in 0..ch.min(2) { let j = i * ch + k; v += if float && bits == 32 { *(p as *const f32).add(j) } else if bits == 16 { *(p as *const i16).add(j) as f32 / 32_768.0 } else if bits == 32 { *(p as *const i32).add(j) as f32 / 2_147_483_648.0 } else { 0.0 }; } } h.meter.push(v / ch.clamp(1, 2) as f32); }
            h.fresh = true; drop(h); cap.ReleaseBuffer(frames)?;
        }
        // With nothing playing, Windows sends nothing at all. Feed silence so the picture settles.
        if got { quiet = 0; } else { quiet += 1; if quiet > 6 { let mut h = out.lock().unwrap(); for _ in 0..(fmt.nSamplesPerSec / 80) { h.meter.push(0.0); } } }
    }
    c.Stop()?; out.lock().unwrap().fresh = false; Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_pause_does_not_move_the_song() {
        let mut p = Player { app: "a".into(), title: "t".into(), artist: String::new(), playing: true, current: true, pos: 10_000, len: 90_000, at: sys::now() - 5_000, rate: 1.0, can_seek: true, can_next: true, can_prev: true, art: None }; let mut c = Clock::default(); c.fix(&mut p, "t", (1, 1)); assert_eq!(p.pos, 10_000);
        p.playing = false; c.fix(&mut p, "t", (1, 1)); assert!((14_990..15_200).contains(&p.pos)); c.at -= 60_000; p.playing = true; c.fix(&mut p, "t", (1, 1)); assert!((14_990..15_300).contains(&p.now(sys::now())), "a minute's pause must not count"); p.pos = 70_000; c.fix(&mut p, "t", (2, 2)); assert_eq!(p.pos, 70_000);
    }
}
/// Talks to a real player called "Kelp test tone". Start one first, then run with `--ignored`.
#[cfg(test)]
mod live {
    use super::*;
    use crate::bus::Event;
    #[test]
    #[ignore]
    fn controls_a_player() {
        let (bus, rx) = Bus::new(); let m = Media::start(bus); let wait = |what: &str, f: &dyn Fn(&Player) -> bool| { let end = std::time::Instant::now() + Duration::from_secs(10); while let Ok(e) = rx.recv_timeout(end.saturating_duration_since(std::time::Instant::now())) { if let Event::Media(v) = e { if let Some(p) = v.into_iter().find(|p| p.title == "Kelp test tone" && f(p)) { return p; } } } panic!("never saw: {what}") };
        let p = wait("playing", &|p| p.playing && p.len > 0); assert_eq!((p.artist.as_str(), p.len / 1000), ("Nobody", 90)); m.send(Do::Toggle(p.app.clone())); wait("paused", &|p| !p.playing); m.send(Do::Seek(p.app.clone(), 60_000)); wait("moved", &|p| (59_000..63_000).contains(&p.pos)); m.send(Do::Toggle(p.app.clone())); wait("playing again", &|p| p.playing);
    }
}
