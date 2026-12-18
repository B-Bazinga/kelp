//! Music: what Windows says is playing, and the sound itself for the visualizers.
use crate::{bus::{Bus, Event}, sys};
use kelp_core::sound::{Meter, BANDS};
use kelp_ui::icons::{self, Icon};
use windows::core::Interface;
use std::{collections::HashMap, sync::{atomic::{AtomicBool, AtomicI64, Ordering::Relaxed}, mpsc::{channel, RecvTimeoutError, Sender}, Arc, Condvar, Mutex}, time::{Duration, Instant}};
use windows::core::Result;
use windows::Foundation::TypedEventHandler;
use windows_future::{AsyncStatus, IAsyncOperation};
use windows::Media::Control::{GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status};
use windows::Media::MediaPlaybackType;
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};
use windows::Win32::Media::{Audio::*, KernelStreaming::WAVE_FORMAT_EXTENSIBLE};
use windows::Win32::System::Com::*;

/// A cover, already made small, with the colour that stands out in it.
pub struct Art { pub id: u64, pub px: kelp_ui::Pixels, /** Its glow, for behind the panel. */ pub glow: kelp_ui::Pixels, pub accent: Option<kelp_ui::theme::Colour> }
impl PartialEq for Art { fn eq(&self, o: &Art) -> bool { self.id == o.id } }
impl std::fmt::Debug for Art { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "Art {}", self.id) } }
impl Art {
    pub fn new(id: u64, px: kelp_ui::Pixels) -> Arc<Art> { Arc::new(Art { id, accent: px.accent(), glow: px.backdrop(), px }) }
    /// Videos have wide pictures, records square ones.
    pub fn wide(&self) -> bool { self.px.w as f32 > self.px.h as f32 * 1.3 }
}
fn art(b: Vec<u8>, app: &str) -> Option<Arc<Art>> {
    let mut px = kelp_ui::gfx::decode(&b, 400)?;
    // A picture with clear corners is a program's logo, not a cover. Browsers send theirs until the real one has loaded.
    let (w, h) = (px.w as usize, px.h as usize); if w < 8 || h < 8 || [0, w - 1, w * (h - 1), w * h - 1].iter().all(|i| px.data[i * 4 + 3] < 40) { return None; }
    // Spotify hands Windows its cover on a 300 pixel card with its logo underneath. Keep the cover.
    if app.to_lowercase().contains("spotify") && px.w == 300 && px.h == 300 { let at = |x: u32, y: u32| { let i = ((y * 300 + x) * 4) as usize; [px.data[i], px.data[i + 1], px.data[i + 2]] }; let first = at(4, 4); if (0..234).step_by(13).all(|y| [4, 16, 28, 270, 284, 296].iter().all(|x| at(*x, y).iter().zip(first).all(|(a, b)| a.abs_diff(b) < 10))) { px = px.crop(33, 0, 234, 234); } }
    Some(Art::new(kelp_ui::gfx::key(&b), px.unbarred()))
}

/// Chrome and its relatives name an installed YouTube Music by this number.
const YT_MUSIC: &str = "cinhimbnkkaeohfgghhklpknlkffjgod";
const BROWSERS: [&str; 8] = ["chrome", "edge", "firefox", "308046b0af4a39cb", "brave", "opera", "vivaldi", "arc"];

/// One program that can be heard, from the Windows volume mixer. `pid` 0 is everything together.
#[derive(Clone, Debug, PartialEq)]
pub struct Voice { pub name: String, pub pid: u32, pub pids: Vec<u32>, pub volume: f32, pub muted: bool }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Player {
    pub app: String, pub title: String, pub artist: String, pub playing: bool, pub current: bool,
    /// Position and length in ms, and when the position was true.
    pub pos: i64, pub len: i64, pub at: i64, pub rate: f64,
    pub can_seek: bool, pub can_next: bool, pub can_prev: bool, pub video: bool, pub art: Option<Arc<Art>>,
}
impl Player {
    pub fn now(&self, now: i64) -> i64 { let p = if self.playing { self.pos + ((now - self.at).max(0) as f64 * self.rate) as i64 } else { self.pos }; if self.len > 0 { p.clamp(0, self.len) } else { p.max(0) } }
    /// Talks, podcasts and films: people want to hop back a little, not skip the whole thing.
    pub fn long(&self) -> bool { self.can_seek && self.len >= 15 * 60_000 }
    /// Something with no end, such as a live stream.
    pub fn live(&self) -> bool { self.len == 0 && self.video }
    pub fn icon(&self) -> &'static Icon { let a = self.app.to_lowercase(); let has = |l: &[&str]| l.iter().any(|x| a.contains(x)); if has(&["spotify"]) { &icons::SPOTIFY_LOGO } else if has(&["youtube", YT_MUSIC]) { &icons::YOUTUBEMUSIC } else if has(&["podcast"]) { &icons::APPLE_PODCASTS_LOGO } else if has(&["discord"]) { &icons::DISCORD_LOGO } else if has(&BROWSERS) { &icons::GLOBE } else { &icons::MUSIC_NOTES } }
    /// "Spotify" from `Spotify.exe` or `SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify`.
    pub fn app_name(&self) -> String { if self.app.to_lowercase().contains(YT_MUSIC) { return "YouTube Music".into(); } let a = self.app.rsplit('!').next().unwrap_or(&self.app); let a = a.rsplit(['\\', '/']).next().unwrap_or(a).trim_end_matches(".exe"); let a = a.split('_').next().unwrap_or(a); let a = a.rsplit('.').next().unwrap_or(a); match a { "308046B0AF4A39CB" => "Firefox".into(), "App" | "" => "Player".into(), "MSEdge" | "msedge" => "Edge".into(), a => { let mut c = a.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() } } }
}

pub enum Do { Toggle(String), Next(String), Prev(String), Seek(String, i64), Look, /** The list of players changed. */ Sessions, /** The details of a song changed, maybe its cover. */ Cover, /** Who can be heard right now. */ Voices, Volume(Vec<u32>, f32), Mute(Vec<u32>, bool) }
#[derive(Clone)]
pub struct Media { tx: Sender<Do>, mix: Sender<Do>, /** Since when it has been waiting for Windows, or 0. */ busy: Arc<AtomicI64> }
impl Media {
    pub fn send(&self, d: Do) { let _ = if matches!(d, Do::Voices | Do::Volume(..) | Do::Mute(..)) { self.mix.send(d) } else { self.tx.send(d) }; }
    /// Windows has not answered for a while, so what Kelp knows about the music is old.
    pub fn stuck(&self) -> bool { let b = self.busy.load(Relaxed); b > 0 && sys::now() - b > 8000 }
    pub fn start(bus: Bus) -> Media {
        let (tx, rx) = channel(); let (mix, knobs) = channel(); let busy = Arc::new(AtomicI64::new(0)); let media = Media { tx: tx.clone(), mix, busy: busy.clone() }; if std::env::var_os("KELP_TEST_NO_MEDIA").is_some() { return media; } let me = tx;
        let b = bus.clone(); std::thread::Builder::new().name("mixer".into()).stack_size(128 * 1024).spawn(move || unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); while let Ok(d) = knobs.recv() { match d { Do::Voices => b.send(Event::Voices(voices().unwrap_or_default())), Do::Volume(p, v) => { let _ = each_voice(|id, _, s| if p.contains(&id) { let _ = s.SetMasterVolume(v, std::ptr::null()); }); } Do::Mute(p, on) => { let _ = each_voice(|id, _, s| if p.contains(&id) { let _ = s.SetMute(on, std::ptr::null()); }); } _ => {} } } }).ok();
        std::thread::Builder::new().name("media".into()).stack_size(256 * 1024).spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED); const GAP: Duration = Duration::from_millis(250); 'connect: loop {
            busy.store(sys::now(), Relaxed); let Ok(m) = Manager::RequestAsync().and_then(|a| wait(&a, 5000)) else { bus.send(Event::Media(vec![])); std::thread::sleep(Duration::from_secs(10)); continue };
            let tell = |tx: &Sender<Do>, d: fn() -> Do| { let tx = tx.clone(); move || { let _ = tx.send(d()); Ok(()) } };
            let l = tell(&me, || Do::Sessions); let _ = m.SessionsChanged(&TypedEventHandler::new(move |_, _| l())); let l = tell(&me, || Do::Look); let _ = m.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| l()));
            let mut seen: Vec<Session> = vec![]; let mut arts: HashMap<String, (String, Option<Arc<Art>>, i64, u64)> = HashMap::new(); let mut last: Vec<Player> = vec![]; let mut clocks: HashMap<String, Clock> = HashMap::new(); let mut sync = true; let mut again; let mut fresh = false; let mut due: Option<Instant> = Some(Instant::now()); let mut read_at = Instant::now() - GAP;
            loop {
                // Wait for news, then read once for all of it. Never more than four times a second: some players report many times a second,
                // and the Windows service behind this starts a thread for every question it has not answered yet.
                while due.is_none_or(|d| d > Instant::now()) {
                    busy.store(0, Relaxed); let left = due.map_or(Duration::from_secs(3600), |d| d.saturating_duration_since(Instant::now())); let soon = |due: &mut Option<Instant>| { let d = Instant::now() + Duration::from_millis(60); *due = Some(due.map_or(d, |x| x.min(d)).max(read_at + GAP)); };
                    match rx.recv_timeout(left) {
                        Ok(Do::Look) => soon(&mut due), Ok(Do::Cover) => { fresh = true; soon(&mut due); } Ok(Do::Sessions) => { sync = true; soon(&mut due); }
                        Ok(d) => { busy.store(sys::now(), Relaxed); let (Do::Toggle(a) | Do::Next(a) | Do::Prev(a) | Do::Seek(a, _)) = &d else { continue }; if let Some(s) = seen.iter().find(|s| s.SourceAppUserModelId().is_ok_and(|i| i == a.as_str())) { let r = match &d { Do::Toggle(_) => s.TryTogglePlayPauseAsync(), Do::Next(_) => s.TrySkipNextAsync(), Do::Prev(_) => s.TrySkipPreviousAsync(), Do::Seek(_, ms) => s.TryChangePlaybackPositionAsync(ms * 10_000 + s.GetTimelineProperties().and_then(|t| t.StartTime()).map_or(0, |t| t.Duration)), _ => continue }; let ok = r.and_then(|r| wait(&r, 2000)).unwrap_or(false); if let (true, Do::Seek(_, ms), Some(c)) = (ok, &d, clocks.get_mut(a)) { c.jump(*ms); soon(&mut due); } } }
                        Err(RecvTimeoutError::Timeout) => {} Err(_) => return,
                    }
                }
                busy.store(sys::now(), Relaxed); read_at = Instant::now();
                // Listen to each session again only when Windows says the list itself has changed.
                if std::mem::take(&mut sync) {
                    let Ok(list) = m.GetSessions() else { std::thread::sleep(Duration::from_secs(3)); continue 'connect }; let old = std::mem::take(&mut seen);
                    for s in list { if !old.contains(&s) { let (a, b, c) = (tell(&me, || Do::Cover), tell(&me, || Do::Look), tell(&me, || Do::Look)); let _ = s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| a())); let _ = s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| b())); let _ = s.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| c())); } seen.push(s); }
                }
                let cur = m.GetCurrentSession().ok().and_then(|s| s.SourceAppUserModelId().ok()).map(|s| s.to_string()).unwrap_or_default(); again = false; let mut lost = false;
                let now: Vec<Player> = seen.iter().filter_map(|s| { let Ok((mut p, thumb, told)) = read(s) else { lost = true; return None }; if p.title.is_empty() { return None; } p.current = p.app == cur;
                    let k = format!("{}\n{}", p.title, p.artist); let a = arts.entry(p.app.clone()).or_default();
                    clocks.entry(p.app.clone()).or_default().fix(&mut p, &k, told);
                    // The cover often arrives a moment after the title, and until then Windows may still hand out the last one. So look again for a while.
                    let ms = sys::now(); if a.0 != k { *a = (k, None, ms + 5000, 0); } else if fresh { a.2 = a.2.max(ms + 1500); }
                    if ms < a.2 { again = true; if let Some(b) = thumb.and_then(|t| bytes(&t).ok()) { let id = kelp_ui::gfx::key(&b); if id != a.3 { a.3 = id; a.1 = art(b, &p.app); } } }
                    p.art = a.1.clone(); Some(p) }).collect(); fresh = false;
                due = again.then(|| Instant::now() + Duration::from_millis(700)); if lost { sync = true; due = Some(Instant::now() + Duration::from_secs(3)); } if now != last { last = now.clone(); bus.send(Event::Media(now)); }
            } }
        }).ok(); media
    }
}
/// Some players say where they are only now and then, and not after a pause or a jump. This keeps count in between.
#[derive(Default)]
struct Clock { song: String, told: (i64, i64), pos: i64, at: i64, playing: bool, /** When Kelp last moved the song itself. */ moved: i64 }
impl Clock {
    /// Windows can take seconds to say where the song is after a jump, so until then this is the truth.
    fn jump(&mut self, to: i64) { self.pos = to; self.at = sys::now(); self.moved = self.at; }
    fn fix(&mut self, p: &mut Player, song: &str, told: (i64, i64)) {
        let late = self.song == song && (self.moved - 60_000..self.moved).contains(&told.1);
        if self.song != song || self.told != told && !late { *self = Clock { song: song.into(), told, pos: p.pos, at: p.at, playing: p.playing, moved: self.moved }; return; }
        if self.playing != p.playing { let now = sys::now(); if self.playing { self.pos += ((now - self.at) as f64 * p.rate) as i64; } self.at = now; self.playing = p.playing; } p.pos = self.pos; p.at = self.at;
    }
}
fn read(s: &Session) -> Result<(Player, Option<IRandomAccessStreamReference>, (i64, i64))> {
    let p = wait(&s.TryGetMediaPropertiesAsync()?, 1500)?; let i = s.GetPlaybackInfo()?; let c = i.Controls()?; let t = s.GetTimelineProperties()?; let now = sys::now();
    // Windows counts from 1601 in 100 ns steps.
    let at = t.LastUpdatedTime().map_or(0, |d| d.UniversalTime / 10_000 - 11_644_473_600_000); let ms = |t: Result<windows::Foundation::TimeSpan>| t.map_or(0, |t| t.Duration / 10_000); let start = ms(t.StartTime());
    Ok((Player { app: s.SourceAppUserModelId()?.to_string(), title: p.Title()?.to_string(), artist: { let a = p.Artist()?.to_string(); if a.is_empty() { p.AlbumArtist()?.to_string() } else { a } }, playing: i.PlaybackStatus()? == Status::Playing, current: false,
        pos: ms(t.Position()) - start, len: Some((ms(t.EndTime()) - start).max(0)).filter(|l| *l < 86_400_000).unwrap_or(0), at: if at > now - 86_400_000 && at <= now { at } else { now }, rate: i.PlaybackRate().and_then(|r| r.Value()).unwrap_or(1.0), can_seek: c.IsPlaybackPositionEnabled().unwrap_or(false), can_next: c.IsNextEnabled().unwrap_or(false), can_prev: c.IsPreviousEnabled().unwrap_or(false), video: p.PlaybackType().and_then(|t| t.Value()).is_ok_and(|t| t == MediaPlaybackType::Video), art: None }, p.Thumbnail().ok(), (ms(t.Position()), at)))
}
/// Waits for Windows, but not for ever: its media service can stop answering.
fn wait<T: windows::core::RuntimeType + 'static>(op: &IAsyncOperation<T>, ms: u64) -> Result<T> { let end = Instant::now() + Duration::from_millis(ms); while op.Status()? == AsyncStatus::Started { if Instant::now() > end { let _ = op.Cancel(); return Err(windows::core::Error::empty()); } std::thread::sleep(Duration::from_millis(3)); } op.GetResults() }
fn bytes(r: &IRandomAccessStreamReference) -> Result<Vec<u8>> { let s = wait(&r.OpenReadAsync()?, 2000)?; let n = s.Size()?.min(12_000_000) as u32; let d = DataReader::CreateDataReader(&s.GetInputStreamAt(0)?)?; let op = d.LoadAsync(n)?; let end = Instant::now() + Duration::from_secs(2); while op.Status()? == AsyncStatus::Started { if Instant::now() > end { let _ = op.Cancel(); return Err(windows::core::Error::empty()); } std::thread::sleep(Duration::from_millis(3)); } let got = op.GetResults()?; let mut v = vec![0; got as usize]; d.ReadBytes(&mut v)?; Ok(v) }

// ---------------------------------------------------------------- the mixer
/// Visits every program that is playing sound: process id, name, volume.
unsafe fn each_voice(mut f: impl FnMut(u32, String, &ISimpleAudioVolume)) -> Result<()> {
    let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?; let m: IAudioSessionManager2 = e.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?; let l = m.GetSessionEnumerator()?;
    for i in 0..l.GetCount()? { let Ok(c) = l.GetSession(i).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue }; if c.IsSystemSoundsSession().0 == 0 || c.GetState()? != AudioSessionStateActive { continue; } let pid = c.GetProcessId().unwrap_or(0); if pid == 0 || pid == std::process::id() { continue; } let Some(n) = sys::program(pid) else { continue }; f(pid, n, &c.cast()?); } Ok(())
}
unsafe fn voices() -> Result<Vec<Voice>> {
    let mut v: Vec<Voice> = vec![]; each_voice(|pid, n, s| { let n = voice_name(&n); let (vol, muted) = (s.GetMasterVolume().unwrap_or(1.0), s.GetMute().is_ok_and(|b| b.as_bool())); match v.iter_mut().find(|x| x.name == n) { Some(x) => { x.pids.push(pid); x.muted &= muted; } None => v.push(Voice { name: n, pid, pids: vec![pid], volume: vol, muted }) } })?; v.sort_by(|a, b| a.name.cmp(&b.name)); Ok(v)
}
/// "Brave" from `brave.exe`.
pub fn voice_name(exe: &str) -> String { let s = exe.trim_end_matches(".exe").trim_end_matches(".EXE"); match s.to_lowercase().as_str() { "msedge" | "msedgewebview2" => "Edge".into(), "vlc" => "VLC".into(), _ => { let mut c = s.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() } } }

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
        std::thread::sleep(Duration::from_millis(20)); let mut got = false; n += 1;
        // Follow the person to their headphones.
        if n % 100 == 0 && e.GetDefaultAudioEndpoint(eRender, eConsole).and_then(|d| d.GetId()).is_ok_and(|i| i.to_string().unwrap_or_default() != id) { break; }
        while cap.GetNextPacketSize()? > 0 {
            let (mut p, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0); cap.GetBuffer(&mut p, &mut frames, &mut flags, None, None)?; let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0; let mut h = out.lock().unwrap(); got = true;
            for i in 0..frames as usize { let mut v = 0.0; if !silent { for k in 0..ch.min(2) { let j = i * ch + k; v += if float && bits == 32 { *(p as *const f32).add(j) } else if bits == 16 { *(p as *const i16).add(j) as f32 / 32_768.0 } else if bits == 32 { *(p as *const i32).add(j) as f32 / 2_147_483_648.0 } else { 0.0 }; } } h.meter.push(v / ch.clamp(1, 2) as f32); }
            h.fresh = true; drop(h); cap.ReleaseBuffer(frames)?;
        }
        // With nothing playing, Windows sends nothing at all. Feed silence so the picture settles.
        if got { quiet = 0; } else { quiet += 1; if quiet > 4 { let mut h = out.lock().unwrap(); for _ in 0..(fmt.nSamplesPerSec / 50) { h.meter.push(0.0); } } }
    }
    c.Stop()?; out.lock().unwrap().fresh = false; Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_pause_does_not_move_the_song() {
        let mut p = Player { app: "a".into(), title: "t".into(), artist: String::new(), playing: true, current: true, pos: 10_000, len: 90_000, at: sys::now() - 5_000, rate: 1.0, can_seek: true, can_next: true, can_prev: true, video: false, art: None }; let mut c = Clock::default(); c.fix(&mut p, "t", (1, 1)); assert_eq!(p.pos, 10_000);
        p.playing = false; c.fix(&mut p, "t", (1, 1)); assert!((14_990..15_200).contains(&p.pos)); c.at -= 60_000; p.playing = true; c.fix(&mut p, "t", (1, 1)); assert!((14_990..15_300).contains(&p.now(sys::now())), "a minute's pause must not count"); p.pos = 70_000; c.fix(&mut p, "t", (2, 2)); assert_eq!(p.pos, 70_000);
    }
    #[test]
    fn a_jump_holds_until_windows_knows() {
        let now = sys::now(); let mut p = Player { title: "t".into(), playing: true, len: 200_000, pos: 10_000, at: now - 4_000, rate: 1.0, ..Default::default() }; let mut c = Clock::default(); c.fix(&mut p, "t", (10_000, now - 4_000)); c.jump(160_000);
        for old in [(10_000, now - 4_000), (13_000, now - 1_000)] { (p.pos, p.at) = old; c.fix(&mut p, "t", old); assert!((160_000..160_500).contains(&p.now(sys::now())), "an older report must not pull it back"); }
        (p.pos, p.at) = (162_000, now + 2_000); c.fix(&mut p, "t", (162_000, now + 2_000)); assert_eq!(p.pos, 162_000);
    }
    #[test]
    fn names_and_icons() {
        let p = |a: &str| Player { app: a.into(), ..Default::default() };
        for (a, n, i) in [("Spotify.exe", "Spotify", "SPOTIFY_LOGO"), ("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "Spotify", "SPOTIFY_LOGO"), ("Brave", "Brave", "GLOBE"), ("308046B0AF4A39CB", "Firefox", "GLOBE"), ("Chrome._crx_cinhimbnkkaeohfgghhklpknlkffjgod", "YouTube Music", "YOUTUBEMUSIC"), ("MSEdge", "Edge", "GLOBE"), ("C:\\x\\foobar2000.exe", "Foobar2000", "MUSIC_NOTES")] { assert_eq!((p(a).app_name().as_str(), p(a).icon().name), (n, i)); }
        assert!(Player { can_seek: true, len: 3_000_000, ..Default::default() }.long()); assert!(Player { video: true, ..Default::default() }.live());
    }
}
/// Talks to a real player. Start one first with `cargo run -p kelp --example tone`, then run with `--ignored`.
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
