//! What Kelp knows and what it does about it. Drawing lives in island.rs and prefs.rs.
use crate::{acp::{self, Live, Said}, ask, own::Own, bus::{Bus, Event, Reply, Weather}, cam::Cam, clip, island::{Isle, Pose, CX, H, TAB_AGENTS, TAB_HOME, TAB_POUCH, TAB_SHOT, TAB_TIME, W}, media::{Art, Do, Ear, Media, Player, Voice}, net, notes::{From, Note}, prefs::{self, Prefs}, snip::{self, Snip}, sys};
use kelp_core::{acp::Happened, activity::{choose, Activity}, agents::{self, After, Agent, Agents, State}, lyrics::Line, pouch::{Item, Pouch}, settings::{self, Motion, Place, Seen, Settings}, sound::BANDS, timers::{self, Kind, Timers, Typed}};
use kelp_ui::{host::{self, defer, App, Name, Spec}, Ui};
use serde::{Deserialize, Serialize};
use std::{collections::{HashMap, HashSet, VecDeque}, sync::mpsc::{Receiver, Sender}};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::DataExchange::AddClipboardFormatListener;
use windows::Win32::UI::{Accessibility::{SetWinEventHook, HWINEVENTHOOK}, Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

pub const ISLAND: Name = "island";
pub const SETTINGS: Name = "settings";

#[derive(Clone, Serialize, Deserialize)]
pub struct Todo { pub text: String, pub done: bool, /** The day it was ticked, so it can leave the next morning. */ #[serde(default)] pub day: i64 }
/// How the search for the words is going: when to ask, for which length, and what came of it and when.
#[derive(Default)]
pub struct Words { due: Option<f64>, len: i64, pub busy: bool, pub none: Option<(f64, bool)> }
/// A short message in the pill.
pub struct Notice { pub text: String, pub detail: String, pub icon: &'static kelp_ui::icons::Icon, pub pose: Pose, pub until: f64, pub secs: f64, pub tab: usize, pub good: bool, /** A timer that rings until someone looks. */ pub alarm: bool }

/// Where the closed island is: its middle and top in pixels, and the screen it is on. `free` once it has let go of the top edge.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Anchor { pub mid: f32, pub top: f32, pub k: f32, pub s: RECT, pub free: bool }
impl Anchor {
    fn at(x: f32, y: f32, s: RECT, k: f32) -> Anchor { let mid = x.min(s.right as f32 - 90.0 * k).max(s.left as f32 + 90.0 * k); let top = y.min(s.bottom as f32 - 52.0 * k).max(s.top as f32); Anchor { mid, top, k, s, free: top > s.top as f32 + 1.0 } }
    /// While it is being carried. Near the top it hangs itself up, and near the middle of the top it finds the middle.
    pub fn carried(x: f32, y: f32, s: RECT, k: f32) -> Anchor { let mut a = Anchor::at(x, y, s, k); let mid = (s.left + s.right) as f32 / 2.0; if a.top - (s.top as f32) < 26.0 * k { a.top = s.top as f32; a.free = false; if (a.mid - mid).abs() < 40.0 * k { a.mid = mid; } } a }
    pub fn centred(&self) -> bool { !self.free && (self.mid - (self.s.left + self.s.right) as f32 / 2.0).abs() < 1.0 }
    /// Where the middle and the top have to be for the open panel to fit on the screen.
    pub fn open(&self) -> (f32, f32) { let (s, k) = (self.s, self.k); let half = 348.0 * k; (self.mid.min(s.right as f32 - half).max(s.left as f32 + half), if self.free { self.top.min(s.bottom as f32 - (crate::island::OPEN_H + 14.0) * k).max(s.top as f32 + 6.0 * k) } else { self.top }) }
}
pub const HOTKEYS: usize = 3;
/// A player that is being opened, so that it can be told to play once it is there.
pub struct Opening { pub name: String, app: String, at: f64, told: u32, pub gave_up: bool }

pub struct Kelp {
    pub bus: Bus, rx: Receiver<Event>, pub set: Settings, pub power: sys::Power, pub motion: Motion,
    pub timers: Timers, pub pouch: Pouch, pub no_thumb: HashSet<u64>, pub thumbs: HashMap<u64, Option<kelp_ui::Pixels>>, pub agents: Agents, replies: HashMap<u64, (Sender<Reply>, f64)>, pub acps: Vec<Live>, next: u64,
    pub media: Media, pub players: Vec<Player>, pub chosen: Option<String>, ear: Ear, pub lyrics: (String, Vec<Line>), pub words: Words, pub music_until: f64, /** A player that went away a moment ago, and when to believe it. */ pub gone: Option<(String, f64)>, pub voices: Vec<Voice>, pub voices_at: f64,
    pub todos: Vec<Todo>, pub weather: Option<Weather>, weather_at: f64, pub mic: Option<bool>, pub usage: sys::Usage, pub notice: Option<Notice>, pub queue: VecDeque<Notice>, pub notes: Vec<Note>, pub unread: usize, low: bool, next_chime: f64,
    pub cam: Option<Cam>, pub cam_trouble: String, pub snip: Snip, pub logos: HashMap<String, Option<(u64, kelp_ui::Pixels)>>, pub anchor: Anchor, paste_to: isize, explorer: u32,
    pub isle: Isle, pub prefs: Prefs, pub full: bool, pub drag: bool, /** Near the top with the button held: listen for a dropped file. */ pub catch: bool,
    /** Widgets people added. */ pub own: Vec<Own>, /** Players that were used before, newest first. */ pub seen: Vec<Seen>, /** Players on this PC, once they were looked for. */ pub found: Option<Vec<Seen>>, pub opening: Option<Opening>, /** Since when another window has been in front of the open island, because a player was started. */ adrift: Option<f64>, pub last_art: Option<std::sync::Arc<Art>>, /** What is left of each plan, and when it was asked. */ pub quota: HashMap<Agent, (Option<ask::Answer>, f64)>,
    back_to: isize, pub hold: bool, pub hotkey_ok: [bool; HOTKEYS], clipboard_paused: bool, minute: u16, pouch_dirty: bool, /** Until when the last thing taken out of the Pouch can come back. */ pub undo_until: f64, pub keep: crate::keep::Keep, pub demo: bool,
}

fn load<T: for<'a> Deserialize<'a> + Default>(name: &str) -> T { sys::read(name).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
fn keep<T: Serialize>(name: &str, v: &T) { if let Ok(b) = serde_json::to_vec_pretty(v) { sys::write(name, &b); } }

/// Presses Ctrl+V for them once the window they came from is in front again.
fn paste_soon() { if let Some(h) = host::hwnd(ISLAND) { unsafe { SetTimer(Some(h), 4, 140, None); } } }
impl Kelp {
    pub fn new() -> Kelp {
        let (bus, rx) = Bus::new(); let set = sys::read("settings.json").map(|b| Settings::parse(&String::from_utf8_lossy(&b))).unwrap_or_default(); let mut pouch = clip::load(); if pouch.expire(sys::now(), set.clipboard_days) { clip::save(&pouch); }
        let today = sys::local().day(); let mut todos: Vec<Todo> = load("todos.json"); todos.retain(|t| !t.done || t.day == today);
        let mut k = Kelp { media: Media::start(bus.clone()), ear: Ear::new(), bus, rx, power: sys::power(), motion: Motion::Full, timers: load("timers.json"), pouch, no_thumb: HashSet::new(), thumbs: HashMap::new(), agents: Agents::default(), replies: HashMap::new(), acps: vec![], next: 0, players: vec![], chosen: None, lyrics: Default::default(), words: Default::default(), music_until: 0.0, gone: None, voices: vec![], voices_at: -9.0, todos, weather: None, weather_at: -1e9, mic: None, usage: Default::default(), notice: None, queue: VecDeque::new(), notes: vec![], unread: 0, low: false, next_chime: 0.0, cam: None, cam_trouble: String::new(), snip: Snip::default(), logos: HashMap::new(), anchor: Anchor { mid: 0.0, top: 0.0, k: 1.0, s: RECT::default(), free: false }, paste_to: 0, explorer: 0,
            isle: Isle::new(&set), prefs: Prefs::default(), full: false, drag: false, catch: false, own: vec![], seen: load("seen.json"), found: None, opening: None, adrift: None, last_art: None, quota: HashMap::new(), back_to: 0, hold: false, hotkey_ok: [true; HOTKEYS], clipboard_paused: false, minute: 99, pouch_dirty: false, undo_until: 0.0, keep: Default::default(), demo: false, set };
        k.think_motion(); k.load_own(); k
    }
    pub fn fresh(&mut self) -> u64 { self.next += 1; self.next }

    // ---------------------------------------------------------------- settings
    /// Saves and applies every change at once.
    pub fn changed(&mut self) { if !self.demo { sys::write("settings.json", self.set.to_text().as_bytes()); } self.think_motion(); self.isle.viz = self.set.viz as usize; self.arrange(); if !self.set.lyrics { self.lyrics = Default::default(); self.words = Words::default(); } else { self.ask_lyrics(); } if !self.set.weather { self.weather = None; } self.weather_at = -1e9; host::wake(ISLAND); host::wake(SETTINGS); }
    fn think_motion(&mut self) { self.motion = if !sys::animations_on() { Motion::Still } else if (self.power.saver || self.power.percent.is_some() && !self.power.plugged) && self.set.motion != Motion::Still { self.set.motion_on_battery } else { self.set.motion }; }
    fn find_anchor(&self) -> Anchor {
        if let Some((x, y)) = self.set.spot { let (s, k) = host::screen_at(x, y + 8); return Anchor::at(x as f32, y as f32, s, k); }
        let (s, k) = host::screen(); let mid = match self.set.place { Place::Centre => (s.left + s.right) as f32 / 2.0, Place::Left => s.left as f32 + 364.0 * k, Place::Right => s.right as f32 - 364.0 * k }; Anchor { mid, top: s.top as f32, k, s, free: false }
    }
    /// Puts the island where the settings say.
    pub fn place(&mut self) { let a = self.find_anchor(); self.anchor = a; self.isle.settle(a); host::place(ISLAND, ((a.mid - CX * a.k).round() as i32, a.top.round() as i32), a.k); }
    pub fn spec(&self) -> Spec { let (s, k) = host::screen(); Spec { title: "Kelp", w: W, h: H, layered: true, origin: (s.left, s.top), scale: k, caption: 0.0, cover: false } }
    pub fn keys_for(&self, i: usize) -> &str { [&self.set.shortcut, &self.set.pouch_shortcut, &self.set.snip_shortcut][i] }
    /// Asks Windows for the shortcuts. Tests never take them from the person at the keyboard.
    pub fn bind(&mut self) { let Some(h) = host::hwnd(ISLAND) else { return }; for i in 0..HOTKEYS { let want = settings::shortcut(self.keys_for(i)); unsafe { let _ = UnregisterHotKey(Some(h), i as i32 + 1); self.hotkey_ok[i] = sys::hands_off() || want.is_some_and(|(m, v)| RegisterHotKey(Some(h), i as i32 + 1, HOT_KEY_MODIFIERS(m) | MOD_NOREPEAT, v).is_ok()); } } }
    /// Lets go of them while new ones are being chosen.
    pub fn unbind(&self) { if let Some(h) = host::hwnd(ISLAND) { for i in 0..HOTKEYS { unsafe { let _ = UnregisterHotKey(Some(h), i as i32 + 1); } } } }
    /// Runs once the island window exists.
    pub fn begin(&mut self) {
        let Some(h) = host::hwnd(ISLAND) else { return }; self.place(); self.bind(); clip::accept(h, self.bus.clone()); sys::tray(h); self.bus.aim(h);
        unsafe { let _ = AddClipboardFormatListener(h); SetTimer(Some(h), 1, 1000, None); SetWinEventHook(EVENT_SYSTEM_CAPTURESTART, EVENT_SYSTEM_CAPTURESTART, None, Some(captured), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS); SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(foreground), 0, 0, WINEVENT_OUTOFCONTEXT); }
        self.bring_back_lost();
        self.explorer = unsafe { RegisterWindowMessageW(windows::core::w!("TaskbarCreated")) };
        // Kelp lives in the background, so it starts with Windows until someone says otherwise.
        if !self.set.startup_set && !self.demo { self.set.startup_set = true; sys::start_with_windows(true); self.changed(); }
        if std::env::args().any(|a| a == "--again") { self.notify(From::Kelp, "Kelp had to start again", "crash.txt says why", Pose::Idle, false, TAB_HOME); }
        if !self.set.set_up { defer(|| prefs::open_welcome()); }
    }

    // ---------------------------------------------------------------- opening and closing
    pub fn open(&mut self, tab: usize, t: f64) {
        if self.full { return; } let was = self.isle.open; self.isle.show(tab, t); if self.notice.as_ref().is_some_and(|n| n.alarm) { self.notice = None; }
        if !was { self.mic = if self.demo { Some(true) } else { sys::mic_muted() }; if self.set.weather { self.weather_check(t); } if self.demo { return; }
            let back = unsafe { GetForegroundWindow() }; self.back_to = back.0 as isize; defer(|| { if let Some(h) = host::hwnd(ISLAND) { front(h); } }); } host::wake(ISLAND);
    }
    /// The tabs stay in the order they were left in.
    pub fn drop_tab(&mut self) { if self.isle.haul.take().is_some_and(|h| h.moved) { let now: Vec<String> = self.isle.order.iter().map(|t| self.tab_name(*t)).collect(); let own = self.own_tabs(); self.set.arrange(&own, &now); self.changed(); } }
    pub fn shut(&mut self, give_back: bool) { if !self.isle.open { return; } self.drop_tab(); self.isle.open = false; self.isle.by_hover = false; self.isle.pick = None; self.isle.leaving = None; self.cam = None; if self.notice.as_ref().is_some_and(|n| n.alarm) { self.notice = None; } if give_back && self.back_to != 0 { let b = self.back_to; defer(move || unsafe { if host::hwnd(ISLAND) == Some(GetForegroundWindow()) { let _ = SetForegroundWindow(HWND(b as _)); } }); } host::wake(ISLAND); }
/// Opens the Pouch ready to pick from with the arrow keys, like the clipboard history in Windows.
    pub fn pick(&mut self, t: f64) { if self.isle.open && self.isle.tab == TAB_POUCH && self.isle.pick.is_some() { return self.shut(true); } self.open(TAB_POUCH, t); if self.isle.open { self.isle.by_key = true; self.isle.pick = Some(0); self.isle.filter = 0; self.isle.find.clear(); self.isle.scroll.jump(0.0); self.isle.to_find = true; } }
    /// Copies something, goes back to the program that was in use, and pastes it there.
    pub fn paste(&mut self, i: Item) { if self.demo { return; } self.paste_to = if self.set.paste_on_pick { self.back_to } else { 0 }; self.shut(true); self.put(i, true); }
    /// Puts something on the clipboard, and maybe pastes it. Pictures are unpacked first, away from the window.
    pub fn put(&mut self, i: Item, paste: bool) { if self.demo { return; } if i.kind == kelp_core::pouch::Kind::Image { let bus = self.bus.clone(); clip::aside(move || bus.send(Event::Ready(clip::ready(&i), paste))); } else { defer(move || { clip::copy(&i); if paste { paste_soon(); } }); } }
    /// The small view of a picture or a file. The first time it is made on the side, and comes a moment later.
    pub fn thumb(&mut self, ui: &mut kelp_ui::ui::Ui, it: &Item) -> (Option<kelp_ui::gfx::Pic>, bool) {
        use kelp_core::pouch::Kind; let one = kelp_ui::gfx::key(("thumb", it.id)); if self.no_thumb.contains(&it.id) || !matches!(it.kind, Kind::Image | Kind::Files) { return (None, false); }
        let p = ui.p.pic(one, || if self.demo { clip::thumb(it) } else { self.thumbs.get_mut(&it.id).and_then(|t| t.take()) }); if p.is_some() { self.thumbs.remove(&it.id); return (p, false); }
        if self.demo { self.no_thumb.insert(it.id); return (None, false); }
        if let std::collections::hash_map::Entry::Vacant(e) = self.thumbs.entry(it.id) { e.insert(None); let (i, bus) = (it.clone(), self.bus.clone()); clip::aside(move || bus.send(Event::Thumb(i.id, clip::thumb(&i)))); } (None, true)
    }

    /// What the closed island should show now.
    pub fn activity(&self, t: f64) -> (Activity, Option<Activity>) {
        let mut a = vec![]; if let Some(n) = &self.notice { a.push(if n.alarm { Activity::TimerDone } else { Activity::Notice }); }
        let (music, agents) = (self.has_tab(0), self.has_tab(TAB_AGENTS)); if agents && self.agents.waiting().is_some() { a.push(Activity::AgentWaiting); } if self.drag || self.isle.caught > t { a.push(Activity::Drop); } if self.timers.list.iter().any(|x| x.running() || self.isle.open) { a.push(Activity::Timer); }
        if music && (self.player().is_some_and(|p| p.playing) || self.music_until > t) { a.push(Activity::Music); } if agents && self.agents.working().is_some() { a.push(Activity::AgentWorking); } choose(&a)
    }

    // ---------------------------------------------------------------- music
    pub fn player(&self) -> Option<&Player> { self.players.iter().find(|p| Some(&p.app) == self.chosen.as_ref()).or_else(|| self.players.iter().find(|p| p.current && p.playing)).or_else(|| self.players.iter().find(|p| p.playing)).or_else(|| self.players.iter().find(|p| p.current)).or(self.players.first()) }
    pub fn song(&self) -> String { self.player().map_or(String::new(), |p| format!("{}\n{}", p.title, p.artist)) }
    pub fn bands(&self, dt: f32, want: bool) -> [f32; BANDS] { let on = want && self.set.react_to_sound && self.motion == Motion::Full; if self.demo { let t = host::time() as f32; return std::array::from_fn(|i| { let f = i as f32; if want { ((0.36 + 0.3 * (t * 2.1 + f * 0.55).sin() * (t * 1.3 + f * 0.21).sin() + (-(t * 1.27).fract() * 4.0).exp() * 0.42 * (1.0 - f / 40.0)) * (1.0 - f / 110.0)).max(0.0) } else { 0.0 } }); } self.ear.want(on); self.ear.bands(dt) }
    fn find_logo(&mut self, app: &str) { if self.logos.contains_key(app) || self.demo || app.starts_with("https:") { return; } let a = app.to_string(); self.logos.insert(a.clone(), None); let bus = self.bus.clone(); std::thread::spawn(move || { unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED); } let l = sys::logo(&a, 64); bus.send(Event::Logo(a, l)); }); }
    /// Remembers where the last song came from, so that it can be opened again.
    fn heard(&mut self) {
        let song = self.song(); if self.set.scene_per_song && self.player().is_some_and(|p| !p.title.is_empty()) { self.next_scene(&song); } let Some(p) = self.player().filter(|p| p.playing && !p.title.is_empty()) else { return };
        let s = Seen { app: p.app.clone(), name: p.app_name(), title: kelp_core::short(&p.title, 120), artist: kelp_core::short(&p.artist, 120) }; self.seen.retain(|o| o.name != s.name); self.seen.insert(0, s); self.seen.truncate(6); if !self.demo { keep("seen.json", &self.seen); }
    }
    /// Looks for the players on this PC, once.
    pub fn find_players(&mut self) { if self.found.is_some() || self.demo { return; } self.found = Some(vec![]); for a in self.seen.iter().map(|s| s.app.clone()).collect::<Vec<_>>() { self.find_logo(&a); } if sys::hands_off() { return; } let bus = self.bus.clone(); std::thread::spawn(move || { unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED); } bus.send(Event::Players(sys::players())); }); }
    /// The players that can be opened, the last one first.
    pub fn launchers(&self) -> Vec<Seen> {
        let found = self.found.clone().unwrap_or_default(); let like = |a: &str, b: &str| { let (a, b) = (a.to_lowercase(), b.to_lowercase()); a == b || a.len() > 3 && b.starts_with(&a) || b.len() > 3 && a.starts_with(&b) }; let mut v: Vec<Seen> = vec![];
        for s in &self.seen { let mut s = s.clone(); if let Some(f) = found.iter().find(|f| like(&f.name, &s.name)) { s.app = f.app.clone(); } if !v.iter().any(|o| like(&o.name, &s.name)) { v.push(s); } } for f in found { if !v.iter().any(|o| like(&o.name, &f.name)) { v.push(f); } }
        for (n, u) in [("YouTube Music", "https://music.youtube.com"), ("Spotify", "https://open.spotify.com")] { if v.len() < 3 && !v.iter().any(|o| like(&o.name, n)) { v.push(Seen { name: n.into(), app: u.into(), ..Default::default() }); } } v
    }
    /// Opens a player. As soon as Windows knows about it, it is told to play.
    pub fn open_music(&mut self, s: &Seen) { let t = host::time(); self.opening = Some(Opening { name: s.name.clone(), app: s.app.clone(), at: t, told: 0, gave_up: false }); if self.demo { return; } let a = s.app.clone(); self.hold = true; defer(move || { sys::open_player(&a); }); }
    fn coax(&mut self, t: f64) {
        // The player has the screen now. The island shows the song for a moment and goes.
        if let Some(a) = self.adrift { if !self.isle.open { self.adrift = None; } else if self.opening.as_ref().is_some_and(|o| !o.gave_up) { self.adrift = Some(t); } else if t - a > 6.0 { self.adrift = None; let mut r = RECT::default(); let p = sys::pointer(); let over = host::hwnd(ISLAND).is_some_and(|h| unsafe { GetWindowRect(h, &mut r) }.is_ok()) && (r.left..r.right).contains(&p.0) && (r.top..r.bottom).contains(&p.1); if over { self.adrift = Some(t); } else { self.back_to = 0; self.shut(false); } } }
        let Some(o) = &mut self.opening else { return }; let secs = t - o.at; if o.gave_up { if secs > 40.0 { self.opening = None; host::wake(ISLAND); } return; } let name = o.name.to_lowercase();
        match self.players.iter().find(|p| { let n = p.app_name().to_lowercase(); n == name || n.len() > 3 && name.starts_with(&n) || name.len() > 3 && n.starts_with(&name) }) {
            Some(p) if p.playing => self.opening = None,
            // Give it a moment to load its song, then ask, and ask again if it was too early.
            Some(p) => if secs > 2.0 + o.told as f64 * 4.0 { o.told += 1; let a = p.app.clone(); self.media.send(Do::Toggle(a)); },
            None => if secs > 6.0 + o.told as f64 * 5.0 && !o.app.starts_with("https:") { o.told += 1; sys::press_play(&o.app); }
        } if let Some(o) = &mut self.opening { if secs > 26.0 { o.gave_up = true; host::wake(ISLAND); } }
    }
    pub fn toggle_music(&mut self) { if let Some(p) = self.player() { let a = p.app.clone(); self.media.send(Do::Toggle(a)); } }
    /// Hops inside something long, such as a podcast.
    pub fn jump(&mut self, ms: i64) { let now = sys::now(); if let Some(p) = self.player() { let (a, to) = (p.app.clone(), (p.now(now) + ms).clamp(0, p.len)); self.isle.scrub = Some((to, host::time() + 1.2)); self.media.send(Do::Seek(a, to)); } }
    pub fn show_player(&mut self) { if self.demo { return; } if let Some(p) = self.player() { let a = p.app.clone(); self.hold = true; self.shut(false); if !self.unhide(&a) { defer(move || { sys::show_player(&a); }); } } }
fn ask_lyrics(&mut self) {
        if !self.set.lyrics || self.demo { return; } let k = self.song(); let Some(p) = self.player() else { return }; if p.title.is_empty() || p.long() || p.live() { self.lyrics = (k, vec![]); self.words = Words::default(); return; } let len = p.len; let t = host::time();
        // Players tell the length a moment after the name, so wait for it. If it changes later, look again.
        if self.lyrics.0 != k { self.lyrics = (k, vec![]); self.words = Words { due: Some(t + 0.8), len, busy: true, none: None }; } else if self.lyrics.1.is_empty() && !self.words.busy && (len - self.words.len).abs() > 3500 { self.words = Words { due: Some(t + 0.5), len, busy: true, none: None }; }
    }
    fn find_words(&mut self, t: f64) { if self.words.due.is_none_or(|d| d > t) || self.demo { return; } self.words.due = None; let k = self.song(); let Some((a, b, len)) = self.player().map(|p| (p.title.clone(), p.artist.clone(), p.len)) else { return }; if k != self.lyrics.0 { return self.ask_lyrics(); } self.words.busy = true; self.words.len = len; net::lyrics(&self.bus, k, a, b, len); }
    fn got_words(&mut self, k: String, l: Option<Vec<Line>>) { if self.lyrics.0 != k { return; } let t = host::time(); self.words.busy = false; match l { Some(l) => { self.words.none = l.is_empty().then_some((t, true)); self.lyrics.1 = l; } None => { self.words.none = Some((t, false)); self.words.due = Some(t + 45.0); } } }

    // ---------------------------------------------------------------- time
    pub fn save_timers(&self) { if !self.demo { keep("timers.json", &self.timers); } if let Some(h) = host::hwnd(ISLAND) { let wait = self.timers.next_end().map(|e| (e - sys::now()).clamp(1, 1 << 30) as u32); unsafe { match wait { Some(w) => { SetTimer(Some(h), 3, w, None); } None => { let _ = KillTimer(Some(h), 3); } } } } }
    pub fn save_todos(&self) { if !self.demo { keep("todos.json", &self.todos); } }
    pub fn start_timer(&mut self, kind: Kind, name: &str, ms: i64) { self.timers.start(kind, name, ms, sys::now()); self.save_timers(); self.isle.splash(310.0, 130.0); host::wake(ISLAND); }
    /// Starts a timer from plain words. False when they make no sense.
    pub fn typed(&mut self, s: &str) -> bool { match timers::typed(s, sys::local().day_ms()) { Some(Typed::For(ms, n)) => self.start_timer(Kind::Countdown, &n, ms), Some(Typed::At(ms, n)) => self.start_timer(Kind::Alarm, &n, ms), None => return false } true }
    fn check_timers(&mut self) {
        let done = self.timers.finished(sys::now(), sys::local().day()); if done.is_empty() { return; } self.save_timers();
        for d in done {
            let text = match d.kind { Kind::Focus => "Focus is done".into(), Kind::Break => "Break is over".into(), Kind::Alarm => d.name.clone(), _ => format!("{} is done", d.name) }; let rings = matches!(d.kind, Kind::Alarm | Kind::Countdown); let t = host::time();
            self.note(From::Timer, &text, if d.kind == Kind::Focus { "Time for a break" } else { "" }, true, TAB_TIME); if self.set.sounds { sys::chime(); self.next_chime = t + 4.0; } self.isle.cheer(t);
            if self.isle.open && self.isle.tab == TAB_TIME { self.isle.said = Some((text.clone(), t + 6.0)); } else { let secs = if rings { 60.0 } else { 9.0 }; self.notice = Some(Notice { text: text.clone(), detail: String::new(), icon: &kelp_ui::icons::TIMER, pose: Pose::Celebrate, until: t + secs, secs, tab: TAB_TIME, good: true, alarm: rings }); }
        } host::wake(ISLAND);
    }

    // ---------------------------------------------------------------- pouch
    pub fn add(&mut self, mut i: Item) { i.at = sys::now(); let id = self.pouch.add(i); self.no_thumb.remove(&id); self.pouch_dirty = true; host::wake(ISLAND); }
    /// A copy made somewhere else is now in the Pouch.
    fn kept(&mut self, i: Item) { let n = kelp_core::short(&i.name(), 60); self.add(i); self.notify(From::Copy, "Kept in the Pouch", n, Pose::Wave, true, TAB_POUCH); }
    pub fn save_pouch(&mut self) { self.pouch_dirty = true; }
    pub fn drop_item(&mut self, id: u64) { if self.pouch.remove(id) { self.went(); } }
    /// Empties one section of the Pouch, or what a search found in it. Pinned things stay.
    pub fn clear_pouch(&mut self, f: kelp_core::pouch::Filter, find: &str) { if self.pouch.clear(f, find) > 0 { self.went(); self.isle.scroll.jump(0.0); } }
    fn went(&mut self) { self.undo_until = host::time() + 12.0; self.save_pouch(); host::wake(ISLAND); if host::hwnd(SETTINGS).is_some() { host::wake(SETTINGS); } }
    pub fn undo(&mut self) { if self.pouch.undo() > 0 { self.no_thumb.clear(); self.save_pouch(); host::wake(ISLAND); } }

    // ---------------------------------------------------------------- agents
    pub fn answer(&mut self, ask: u64, choice: &str, yes: bool) {
        let now = sys::now(); if let Some((tx, _)) = self.replies.remove(&ask) { let _ = tx.send(if yes { Reply::Yes } else { Reply::No }); }
        for l in &mut self.acps { let v = l.talk.answer(ask, Some(choice)); l.send(v); } self.agents.answered(ask, now); self.isle.answered = Some((yes, host::time())); host::wake(ISLAND);
    }
    /// Hands the question back to the terminal, where the agent asks it the normal way.
    pub fn to_terminal(&mut self, key: &str) {
        let Some(s) = self.agents.get(key) else { return }; if let Some(a) = s.ask.take() { s.state = State::Waiting; s.summary = "Waiting in the terminal".into(); if let Some((tx, _)) = self.replies.remove(&a.id) { let _ = tx.send(Reply::Terminal); } }
        let Some((w, p)) = self.isle.windows.get(key).cloned() else { return }; self.hold = true; self.shut(false); defer(move || { sys::show_terminal(w, &p); });
    }
    pub fn start_agent(&mut self, a: Agent, folder: &str, task: &str) -> Result<(), String> {
        let id = self.fresh(); let l = Live::start(id, a, folder, task, &self.bus)?; let key = l.key.clone(); self.acps.push(l); let now = sys::now(); let s = self.agents.open(&key, a, folder, now); s.ours = true; s.state = State::Thinking; s.summary = if acp::command(a).is_some_and(|c| c.1) { "Starting. The first time, this downloads the agent's adapter.".into() } else { "Starting".into() }; self.isle.agent = Some(key); self.isle.new_agent = false; Ok(())
    }
    pub fn reply_agent(&mut self, key: &str, text: &str) { let now = sys::now(); if let Some(l) = self.acps.iter_mut().find(|l| l.key == key) { let v = l.talk.prompt(text); l.send(v); if let Some(s) = self.agents.get(key) { s.state = State::Thinking; s.summary = text.into(); s.since = now; s.touched = now; } } }
    pub fn stop_agent(&mut self, key: &str) { if let Some(i) = self.acps.iter().position(|l| l.key == key) { if self.acps[i].talk.busy { let v = self.acps[i].talk.cancel(); self.acps[i].send(v); if let Some(s) = self.agents.get(key) { s.ask = None; s.summary = "Stopping".into(); } } else { self.acps.remove(i); self.agents.close(key); } } else { self.agents.close(key); } }
    fn after(&mut self, a: After, agent: Agent, key: &str) {
        let (folder, summary) = self.agents.get(key).map(|s| (s.folder.clone(), s.summary.clone())).unwrap_or_default(); let place = if folder.is_empty() { String::new() } else { format!("in {folder}") };
        match a {
            After::Asked => { self.note(From::Agent(agent), &format!("{} needs an answer", agent.short()), &place, true, TAB_AGENTS); self.isle.asked_at = host::time(); if self.set.sounds { sys::chime(); } }
            After::Finished => self.notify(From::Agent(agent), format!("{} is done", agent.short()), place, Pose::Celebrate, true, TAB_AGENTS),
            After::Failed => self.notify(From::Agent(agent), format!("{} stopped", agent.short()), if summary.is_empty() { place } else { kelp_core::short(&summary, 60) }, Pose::Idle, false, TAB_AGENTS), After::Nothing => {}
        }
    }
    fn hook(&mut self, a: Agent, v: serde_json::Value, pids: Vec<u32>, window: isize, tx: Option<Sender<Reply>>, ask: u64) {
        let now = sys::now(); let tool = v["tool_name"].as_str().unwrap_or(""); let key = format!("{}:{}", a.id(), v["session_id"].as_str().unwrap_or("")); 
        // A second question replaces the first on screen, so the first goes back to its terminal.
        if tx.is_some() { if let Some(old) = self.agents.get(&key).and_then(|s| s.ask.as_ref().map(|a| a.id)) { if let Some((tx, _)) = self.replies.remove(&old) { let _ = tx.send(Reply::Terminal); } } }
        // Without the Agents tab nobody could answer here, so the terminal asks.
        if !self.has_tab(TAB_AGENTS) { if let Some(tx) = tx { let _ = tx.send(Reply::Terminal); } return; }
        let r = self.agents.hook(a, &v, pids.first().copied().unwrap_or(0), ask, now);
        if let Some(tx) = tx { if agents::needs_terminal(tool) { let _ = tx.send(Reply::Terminal); if let Some(s) = self.agents.get(&key) { s.ask = None; } } else { self.replies.insert(ask, (tx, host::time())); } }
        if let Some(p) = pids.iter().find(|p| !self.isle.owners.get(&key).is_some_and(|o| o == *p) && is_agent(**p)).or_else(|| pids.iter().find(|p| self.isle.owners.get(&key) == Some(p))) { self.isle.owners.insert(key.clone(), *p); }
        if !pids.is_empty() { self.isle.windows.insert(key.clone(), (window, pids)); } if r == After::Asked { self.look_at(&key); } self.after(r, a, &key);
    }
    /// Brings a new question forward, unless the person is already looking at one.
    fn look_at(&mut self, key: &str) { let busy = self.isle.agent.clone().is_some_and(|k| self.agents.get(&k).is_some_and(|s| s.ask.is_some())); if !busy { self.isle.agent = Some(key.into()); self.isle.new_agent = false; self.isle.read_at.jump(0.0); } }
    /// Closing a terminal ends the agent in it without a word, so look whether it is still there.
    fn closed_agents(&mut self) { let gone: Vec<String> = self.isle.owners.iter().filter(|(_, p)| !is_agent(**p)).map(|(k, _)| k.clone()).collect(); for k in gone { self.isle.owners.remove(&k); self.isle.windows.remove(&k); if let Some(a) = self.agents.get(&k).and_then(|s| s.ask.as_ref().map(|a| a.id)) { self.replies.remove(&a); } self.agents.list.retain(|s| s.key != k || s.ours); } }
    fn acp(&mut self, id: u64, s: Said) {
        let ask = self.fresh() | 1 << 40; let now = sys::now(); let Some(i) = self.acps.iter().position(|l| l.id == id) else { return }; let (key, agent) = (self.acps[i].key.clone(), self.acps[i].agent);
        let h = match s { Said::Line(v) => self.acps[i].hear(&v, ask), Said::Ended => { self.acps.remove(i); if let Some(s) = self.agents.get(&key) { s.ours = false; s.ask = None; if s.state != State::Done { s.state = State::Error; s.summary = format!("{} closed before it finished.", agent.name()); self.after(After::Failed, agent, &key); } } return; } };
        for h in h {
            let Some(s) = self.agents.get(&key) else { return }; s.touched = now; let mut set = |st: State, t: String| { if s.state != st { s.since = now; } s.state = st; if !t.is_empty() { s.summary = t; } };
            let r = match h {
                Happened::Ready => { set(State::Thinking, "Thinking".into()); After::Nothing } Happened::Text => { set(State::Working, String::new()); After::Nothing } Happened::Tool(t) => { if s.ask.is_none() { set(if t == "Thinking" { State::Thinking } else { State::Working }, t); } After::Nothing }
                Happened::Asked(a) => { set(State::Waiting, a.title.clone()); s.ask = Some(a); After::Asked } Happened::Finished => { set(State::Done, "Finished".into()); s.ask = None; After::Finished }
                Happened::Failed(e) => { set(State::Error, e); After::Failed } Happened::NeedsSignIn => { set(State::Error, format!("Sign in first: run `{}` in a terminal.", agent.id())); After::Failed }
            }; if r == After::Asked { self.look_at(&key); } self.after(r, agent, &key);
        }
    }

    /// Asks the agents how much of their plan is left, at most every five minutes and only while someone looks.
    pub fn ask_quota(&mut self, t: f64) { if self.demo || !self.set.show_quota { return; } for a in [Agent::Claude, Agent::Codex] { if !self.isle.has(a) { continue; } let q = self.quota.entry(a).or_insert((None, -1e9)); if t - q.1 > 300.0 { q.1 = t; ask::quota(&self.bus, a); } } }

    // ---------------------------------------------------------------- events
    fn weather_check(&mut self, t: f64) { if self.set.weather && t - self.weather_at > 1200.0 { if let Some(at) = self.set.city_at { self.weather_at = t; net::weather(&self.bus, at, self.set.fahrenheit); } } }
    fn poll(&mut self) {
        while let Ok(e) = self.rx.try_recv() {
            match e {
                Event::Media(mut p) => {
                    // Browsers drop out for a moment between two songs. Keep showing the last one meanwhile.
                    if let Some(cur) = self.player().cloned() { p.retain(|q| q.app != cur.app || !q.title.is_empty()); if p.iter().any(|q| q.app == cur.app) { self.gone = None; } else if !p.iter().any(|q| q.playing) { let t = host::time(); if t < self.gone.get_or_insert((cur.app.clone(), t + 2.5)).1 { p.insert(0, cur); } } else { self.gone = None; } }
                    let (was, on) = (self.song(), self.player().is_some_and(|p| p.playing)); self.players = p; if self.chosen.as_ref().is_some_and(|c| !self.players.iter().any(|p| &p.app == c)) { self.chosen = None; }
                    if on && !self.player().is_some_and(|p| p.playing) { self.music_until = host::time() + 4.0; } self.ask_lyrics(); if self.song() != was { self.heard(); if let Some(p) = self.player().filter(|p| p.playing && !p.title.is_empty()) { let (t, a) = (p.title.clone(), p.artist.clone()); self.notify(From::Song, t, a, Pose::Wave, true, 0); } }
                    for a in self.players.iter().map(|p| p.app.clone()).collect::<Vec<_>>() { self.find_logo(&a); } if let Some(a) = self.player().and_then(|p| p.art.clone()) { self.last_art = Some(a); } if self.player().is_some_and(|p| p.playing) { self.opening = None; } self.mind(host::time());
                }
                Event::Closing(w) => self.closing(w),
                Event::Voices(v) => self.voices = v,
                Event::Players(p) => { for s in &p { self.find_logo(&s.app); } self.found = Some(p); }
                Event::Scene(tag, s) => self.hang(tag, s),
                Event::Quota(a, r) => { let t = host::time(); if r.is_err() && matches!(self.quota.get(&a), Some((Some(Ok(_)), _))) { self.quota.entry(a).and_modify(|q| q.1 = t); } else { self.quota.insert(a, (Some(r), t)); } }
                Event::Got(id, name, url, v) => self.got_own(&id, &name, &url, v),
                Event::Made(n, r) => self.prefs.made(n, r), Event::Library(v) => self.prefs.came(v),
                Event::Lyrics(k, l) => self.got_words(k, l), Event::Weather(w) => self.weather = Some(w),
                Event::City(c) => { self.prefs.looking = false; match c { Some((n, a, b)) => { self.set.city = n.clone(); self.prefs.city = n; self.set.city_at = Some((a, b)); self.set.weather = true; self.prefs.city_bad = false; self.changed(); self.weather_check(host::time()); } None => self.prefs.city_bad = true } }
                Event::Drag(on) => { self.drag = on; }
                Event::Dropped(i) => { self.drag = false; self.catch = false; if let Some(i) = i { self.isle.caught = host::time() + 0.5; self.isle.open_after_catch = true; self.add(i); } }
                Event::Hook(a, v, p, w, tx, ask) => self.hook(a, v, p, w, tx, ask),
                Event::HookGone(ask) => { self.replies.remove(&ask); for s in &mut self.agents.list { if s.ask.as_ref().is_some_and(|a| a.id == ask) { s.ask = None; s.state = State::Working; } } }
                Event::Acp(id, s) => self.acp(id, s),
                Event::Command(c) => self.command(&c),
                Event::Logo(a, l) => if let Some(l) = l { let n = self.fresh(); self.logos.insert(a, Some((n, l))); },
                Event::Camera(e) => if let Some(e) = e { self.cam = None; self.cam_trouble = e; },
                Event::Copied(i) => if let Some(i) = i { self.kept(i); },
                Event::Ready(r, paste) => if let Some(r) = r { defer(move || { clip::place(&r); if paste { paste_soon(); } }); } else { self.trouble("That picture is gone"); },
                Event::Thumb(id, px) => { if px.is_none() { self.thumbs.remove(&id); self.no_thumb.insert(id); } else if self.thumbs.contains_key(&id) { self.thumbs.insert(id, px); } host::wake(ISLAND); }
                Event::Captured(r, photo) => { let what = if photo { "Photo" } else { "Screenshot" }; match r { Some((i, f)) => { let c = i.clone(); self.add(i); if !sys::hands_off() { self.put(c, false); } self.notify(From::Capture, format!("{what} saved"), if f.is_some() { "In the Pouch and Pictures" } else { "In the Pouch, ready to paste" }, Pose::Celebrate, true, TAB_POUCH); } None => self.trouble(&format!("{what} could not be saved")) } }
            }
        } host::wake(ISLAND); if host::hwnd(SETTINGS).is_some() { host::wake(SETTINGS); }
    }
    /// The player really is gone.
    pub fn let_go(&mut self, t: f64) -> Option<f64> { let (app, at) = self.gone.clone()?; if t < at { return Some(at - t); } self.gone = None; if self.player().is_some_and(|p| p.playing) { self.music_until = t + 1.0; } self.players.retain(|p| p.app != app); None }
    fn command(&mut self, c: &str) {
        let (a, rest) = c.split_once(' ').unwrap_or((c, "")); let t = host::time();
        match a { "open" => { let tab = self.best_tab(); self.open(tab, t) } "settings" => defer(|| prefs::open()), "timer" => { if self.typed(rest) { self.open(TAB_TIME, t); } } "quit" => self.quit(), "pouch" => self.pick(t), "snip" => defer(|| snip::start(false)), "screenshot" => defer(|| snip::start(true)), "camera" => self.open(TAB_SHOT, t), _ => {} }
    }
    pub fn quit(&mut self) { self.let_all_go(); if self.pouch.forget() { self.pouch_dirty = true; } self.save_now(); self.acps.clear(); for (_, (tx, _)) in self.replies.drain() { let _ = tx.send(Reply::Terminal); } defer(sys::untray); host::quit(); }
    fn save_now(&mut self) { if self.pouch_dirty && !self.demo { self.pouch_dirty = false; clip::save(&self.pouch); } }
    /// The tab that fits what is going on.
    pub fn best_tab(&self) -> usize { let t = match self.activity(host::time()).0 { Activity::TimerDone | Activity::Timer => TAB_TIME, Activity::AgentWaiting | Activity::AgentWorking => TAB_AGENTS, Activity::Drop => TAB_POUCH, Activity::Music => 0, Activity::Notice => self.notice.as_ref().map_or(TAB_HOME, |n| n.tab), Activity::Rest => self.isle.tab }; if self.has_tab(t) { t } else { self.isle.order.first().copied().unwrap_or(TAB_HOME) } }

    /// Says so once when the battery runs low, and again only after it has been charged.
    fn battery(&mut self) { let Some(p) = self.power.percent else { return }; if self.power.plugged || p > 25 { self.low = false; } else if p <= 15 && !self.low { self.low = true; self.notify(From::Battery, format!("{p}% battery left"), "Plug in soon", Pose::Idle, false, TAB_HOME); } }
    fn second(&mut self, h: HWND) {
        let t = host::time(); if !self.players.is_empty() && self.media.stuck() { self.players.clear(); self.gone = None; host::wake(ISLAND); } self.check_timers(); self.coax(t); self.find_words(t); if t > self.undo_until && self.pouch.forget() { self.pouch_dirty = true; } self.mind(t); self.save_now(); let l = sys::local(); let m = l.m; let mut draw = self.isle.open || host::hwnd(SETTINGS).is_some();
        if m != self.minute { self.minute = m; draw = true; self.power = sys::power(); self.battery(); self.agents.tidy(sys::now()); self.closed_agents(); if m % 10 == 0 && self.pouch.expire(sys::now(), self.set.clipboard_days) { self.pouch_dirty = true; } let d = l.day(); let n = self.todos.len(); self.todos.retain(|x| !x.done || x.day == d); if n != self.todos.len() { self.save_todos(); } }
        if self.isle.open { self.mic = sys::mic_muted(); self.weather_check(t); } if host::hwnd(SETTINGS).is_some() { self.usage.read(); }
        if let Some(n) = &self.notice { if n.until < t { self.next_notice(t); draw = true; } else if n.alarm && self.set.sounds && t > self.next_chime { self.next_chime = t + 4.0; sys::chime(); } }
        // An unanswered question goes back to the terminal, so nobody sits waiting there for Kelp.
        let old: Vec<u64> = self.replies.iter().filter(|(_, (_, at))| t - at > 150.0).map(|r| *r.0).collect(); for a in old { if let Some((tx, _)) = self.replies.remove(&a) { let _ = tx.send(Reply::Terminal); } for s in &mut self.agents.list { if s.ask.as_ref().is_some_and(|x| x.id == a) { s.ask = None; s.summary = "Waiting in the terminal".into(); } } draw = true; }
        let full = self.set.hide_in_fullscreen && sys::full_screen(h, self.anchor.s); if full != self.full { self.full = full; if full { self.shut(false); } defer(move || host::show(ISLAND, !full)); } if draw { host::wake(ISLAND); if host::hwnd(SETTINGS).is_some() { host::wake(SETTINGS); } }
    }
    /// Follows a held mouse button, in case it is carrying a file towards the top of the screen.
    fn follow(&mut self, h: HWND) {
        unsafe {
            let held = GetAsyncKeyState(if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON.0 } else { VK_LBUTTON.0 } as i32) < 0; let mut p = Default::default(); let _ = GetCursorPos(&mut p); let a = self.anchor; let (dx, dy) = ((p.x as f32 - a.mid).abs() / a.k, (p.y as f32 - a.top) / a.k);
            // Hanging at the top it waits with open arms. Elsewhere it only watches its own surroundings.
            let near = held && self.isle.carry.is_none() && !self.isle.open && dx < if a.free { 150.0 } else { 300.0 } && (0.0..84.0).contains(&dy); if near != self.catch && !self.drag { self.catch = near; host::wake(ISLAND); } if !held { let _ = KillTimer(Some(h), 2); if self.catch { self.catch = false; host::wake(ISLAND); } }
        }
    }
}

/// Puts a window in front. Windows only allows that for a program that just got input, which a click or shortcut is.
fn front(h: HWND) { unsafe { if !SetForegroundWindow(h).as_bool() { // Tapping Alt counts as input.
    let k = |f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: f, ..Default::default() } } }; SendInput(&[k(KEYBD_EVENT_FLAGS(0)), k(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32); let _ = SetForegroundWindow(h); } let _ = SetFocus(Some(h)); } }
fn is_agent(pid: u32) -> bool { sys::program(pid).is_some_and(|n| matches!(n.to_lowercase().trim_end_matches(".exe"), "claude" | "codex" | "gemini" | "node" | "bun" | "deno")) }
unsafe extern "system" fn captured(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) { if let Some(h) = host::hwnd(ISLAND) { SetTimer(Some(h), 2, 60, None); } }
unsafe extern "system" fn foreground(_: HWINEVENTHOOK, _: u32, w: HWND, _: i32, _: i32, _: u32, _: u32) { if let Some(h) = host::hwnd(ISLAND) { if w != h { let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } let _ = PostMessageW(Some(h), WM_TIMER, WPARAM(1), LPARAM(0)); } }

impl App for Kelp {
    fn frame(&mut self, win: Name, ui: &mut Ui) -> (f32, f32, f32, f32) { if win == ISLAND { self.island(ui) } else if win == snip::SNIP { self.snip_frame(ui); (0.0, 0.0, 0.0, 0.0) } else { self.prefs(win, ui); (0.0, 0.0, 0.0, 0.0) } }
    fn any(&mut self) -> &mut dyn std::any::Any { self }
    fn still(&self) -> bool { self.motion == Motion::Still }
    fn closed(&mut self, win: Name) { self.prefs.startup = None; if self.prefs.keys.take().is_some() { self.bind(); } if win == prefs::WELCOME { self.set.set_up = true; self.changed(); } defer(move || host::close(win)); }
    fn message(&mut self, win: Name, h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<isize> {
        if win == snip::SNIP && msg == WM_ACTIVATE && wp.0 & 0xFFFF == 0 { defer(|| host::close(snip::SNIP)); return None; } if win != ISLAND { return None; } let t = host::time(); if self.explorer != 0 && msg == self.explorer { sys::tray(h); return None; }
        match msg {
            crate::bus::POLL => { self.poll(); Some(0) }
            WM_TIMER => { match wp.0 { 1 => self.second(h), 2 => self.follow(h), 3 => { self.check_timers(); self.save_timers(); } 4 => unsafe { let _ = KillTimer(Some(h), 4); let f = GetForegroundWindow(); if self.paste_to != 0 && f.0 as isize == self.paste_to { sys::press_paste(); } self.paste_to = 0; } _ => return None } Some(0) }
            WM_CLIPBOARDUPDATE => { if self.set.clipboard && !self.clipboard_paused { let skip = self.set.clipboard_skip_apps.clone(); match clip::read(h, &skip) { Some(clip::Got::Ready(i)) => self.kept(i), Some(p) => { let bus = self.bus.clone(); clip::aside(move || bus.send(Event::Copied(p.finish()))); } None => {} } } Some(0) }
            WM_HOTKEY => { if wp.0 == 2 { self.pick(t); } else if wp.0 == 3 { defer(|| snip::start(false)); } else if self.isle.open { self.shut(true); } else { let b = self.best_tab(); self.open(b, t); self.isle.by_key = true; } Some(0) }
            WM_ACTIVATE => { if wp.0 & 0xFFFF == 0 && !self.hold && self.isle.open { self.back_to = 0; self.shut(false); } self.adrift = (wp.0 & 0xFFFF == 0 && self.hold && self.isle.open && self.opening.is_some()).then(host::time); self.hold = false; None }
            WM_POWERBROADCAST => { self.power = sys::power(); self.think_motion(); self.battery(); self.check_timers(); host::wake(ISLAND); None }
            WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE => { self.think_motion(); self.place(); None }
            WM_ENDSESSION => { self.save_now(); None }
            sys::TRAY => { match lp.0 as u32 & 0xFFFF { WM_LBUTTONUP => { let b = self.best_tab(); self.open(b, t); } WM_RBUTTONUP => { let (paused, quiet) = (self.clipboard_paused, self.set.quiet); defer(move || { let starts = sys::starts_with_windows(); let m = sys::menu(h, &[("Open Kelp", false), ("Open the Pouch", false), ("Take a screenshot", false), ("Settings", false), ("", false), ("Quiet notifications", quiet), ("Pause clipboard history", paused), ("Start with Windows", starts), ("", false), ("Quit Kelp", false)]); with(move |k| match m { Some(0) => { let b = k.best_tab(); k.open(b, host::time()) } Some(1) => k.open(TAB_POUCH, host::time()), Some(2) => defer(|| snip::start(false)), Some(3) => defer(|| prefs::open()), Some(5) => { k.set.quiet ^= true; k.changed(); } Some(6) => k.clipboard_paused = !k.clipboard_paused, Some(7) => { if !k.demo { sys::start_with_windows(!starts); } k.prefs.startup = None; host::wake(SETTINGS); } Some(9) => k.quit(), _ => {} }); }); } _ => {} } Some(0) }
            _ => None,
        }
    }
}
/// Reaches this app from deferred work.
pub fn with(f: impl FnOnce(&mut Kelp)) { host::with_app(|a| if let Some(k) = a.any().downcast_mut::<Kelp>() { f(k) }); }
