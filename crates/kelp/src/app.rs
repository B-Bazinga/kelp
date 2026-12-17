//! What Kelp knows and what it does about it. Drawing lives in island.rs and prefs.rs.
use crate::{acp::{self, Live, Said}, bus::{Bus, Event, Reply, Weather}, clip, island::{Isle, Pose, CX, H, TAB_AGENTS, TAB_HOME, TAB_POUCH, TAB_TIME, W}, media::{Do, Ear, Media, Player, Voice}, net, prefs::{self, Prefs}, sys};
use kelp_core::{acp::Happened, activity::{choose, Activity}, agents::{self, After, Agent, Agents, State}, lyrics::Line, pouch::{Item, Pouch}, settings::{self, Motion, Place, Settings}, sound::BANDS, timers::{self, Kind, Timers, Typed}};
use kelp_ui::{host::{self, defer, App, Name, Spec}, Ui};
use serde::{Deserialize, Serialize};
use std::{collections::{HashMap, HashSet}, sync::mpsc::{Receiver, Sender}};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::DataExchange::AddClipboardFormatListener;
use windows::Win32::UI::{Accessibility::{SetWinEventHook, HWINEVENTHOOK}, Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

pub const ISLAND: Name = "island";
pub const SETTINGS: Name = "settings";

#[derive(Clone, Serialize, Deserialize)]
pub struct Todo { pub text: String, pub done: bool, /** The day it was ticked, so it can leave the next morning. */ #[serde(default)] pub day: i64 }
/// A short message in the pill.
pub struct Notice { pub text: String, pub pose: Pose, pub until: f64, pub tab: usize, pub good: bool, /** A timer that rings until someone looks. */ pub alarm: bool }

pub struct Kelp {
    pub bus: Bus, rx: Receiver<Event>, pub set: Settings, pub power: sys::Power, pub motion: Motion,
    pub timers: Timers, pub pouch: Pouch, pub no_thumb: HashSet<u64>, pub agents: Agents, replies: HashMap<u64, (Sender<Reply>, f64)>, pub acps: Vec<Live>, next: u64,
    pub media: Media, pub players: Vec<Player>, pub chosen: Option<String>, ear: Ear, pub lyrics: (String, Vec<Line>), pub music_until: f64, /** A player that went away a moment ago, and when to believe it. */ pub gone: Option<(String, f64)>, pub voices: Vec<Voice>, pub voices_at: f64,
    pub todos: Vec<Todo>, pub weather: Option<Weather>, weather_at: f64, pub mic: Option<bool>, pub usage: sys::Usage, pub notice: Option<Notice>, next_chime: f64,
    pub isle: Isle, pub prefs: Prefs, pub full: bool, pub drag: bool, /** Near the top with the button held: listen for a dropped file. */ pub catch: bool,
    back_to: isize, pub hold: bool, pub hotkey_ok: bool, clipboard_paused: bool, minute: u16, pouch_dirty: bool, pub demo: bool,
}

fn load<T: for<'a> Deserialize<'a> + Default>(name: &str) -> T { sys::read(name).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
fn keep<T: Serialize>(name: &str, v: &T) { if let Ok(b) = serde_json::to_vec_pretty(v) { sys::write(name, &b); } }

impl Kelp {
    pub fn new() -> Kelp {
        let (bus, rx) = Bus::new(); let set = sys::read("settings.json").map(|b| Settings::parse(&String::from_utf8_lossy(&b))).unwrap_or_default(); let mut pouch = clip::load(); if pouch.expire(sys::now(), set.clipboard_days) { clip::save(&pouch); }
        let today = sys::local().day(); let mut todos: Vec<Todo> = load("todos.json"); todos.retain(|t| !t.done || t.day == today);
        let mut k = Kelp { media: Media::start(bus.clone()), ear: Ear::new(), bus, rx, power: sys::power(), motion: Motion::Full, timers: load("timers.json"), pouch, no_thumb: HashSet::new(), agents: Agents::default(), replies: HashMap::new(), acps: vec![], next: 0, players: vec![], chosen: None, lyrics: Default::default(), music_until: 0.0, gone: None, voices: vec![], voices_at: -9.0, todos, weather: None, weather_at: -1e9, mic: None, usage: Default::default(), notice: None, next_chime: 0.0,
            isle: Isle::new(set.viz), prefs: Prefs::default(), full: false, drag: false, catch: false, back_to: 0, hold: false, hotkey_ok: true, clipboard_paused: false, minute: 99, pouch_dirty: false, demo: false, set };
        k.think_motion(); k
    }
    pub fn fresh(&mut self) -> u64 { self.next += 1; self.next }

    // ---------------------------------------------------------------- settings
    /// Saves and applies every change at once.
    pub fn changed(&mut self) { if !self.demo { sys::write("settings.json", self.set.to_text().as_bytes()); } self.think_motion(); self.isle.viz = self.set.viz as usize; if !self.set.lyrics { self.lyrics = Default::default(); } else { self.ask_lyrics(); } if !self.set.weather { self.weather = None; } self.weather_at = -1e9; host::wake(ISLAND); host::wake(SETTINGS); }
    fn think_motion(&mut self) { self.motion = if !sys::animations_on() { Motion::Still } else if (self.power.saver || self.power.percent.is_some() && !self.power.plugged) && self.set.motion != Motion::Still { self.set.motion_on_battery } else { self.set.motion }; }
    pub fn place(&self) {
        let (s, k) = host::screen(); let room = 24.0; let mid = match self.set.place { Place::Centre => (s.left + s.right) as f32 / 2.0, Place::Left => s.left as f32 + (340.0 + room) * k, Place::Right => s.right as f32 - (340.0 + room) * k };
        host::place(ISLAND, ((mid - CX * k).round() as i32, s.top), k);
    }
    pub fn spec(&self) -> Spec { let (s, k) = host::screen(); Spec { title: "Kelp", w: W, h: H, layered: true, origin: (s.left, s.top), scale: k, caption: 0.0 } }
    pub fn bind(&mut self) { let want = settings::shortcut(&self.set.shortcut); let Some(h) = host::hwnd(ISLAND) else { return }; unsafe { let _ = UnregisterHotKey(Some(h), 1); self.hotkey_ok = want.is_some_and(|(m, v)| RegisterHotKey(Some(h), 1, HOT_KEY_MODIFIERS(m) | MOD_NOREPEAT, v).is_ok()); } }
    /// Runs once the island window exists.
    pub fn begin(&mut self) {
        let Some(h) = host::hwnd(ISLAND) else { return }; self.place(); self.bind(); clip::accept(h, self.bus.clone()); sys::tray(h); self.bus.aim(h);
        unsafe { let _ = AddClipboardFormatListener(h); SetTimer(Some(h), 1, 1000, None); SetWinEventHook(EVENT_SYSTEM_CAPTURESTART, EVENT_SYSTEM_CAPTURESTART, None, Some(captured), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS); SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(foreground), 0, 0, WINEVENT_OUTOFCONTEXT); }
        if !self.set.set_up { defer(|| prefs::open_welcome()); }
    }

    // ---------------------------------------------------------------- opening and closing
    pub fn open(&mut self, tab: usize, t: f64) {
        if self.full { return; } let was = self.isle.open; self.isle.show(tab, t); if self.notice.as_ref().is_some_and(|n| n.alarm) { self.notice = None; }
        if !was { self.mic = if self.demo { Some(true) } else { sys::mic_muted() }; if self.set.weather { self.weather_check(t); } if self.demo { return; }
            let back = unsafe { GetForegroundWindow() }; self.back_to = back.0 as isize; defer(|| { if let Some(h) = host::hwnd(ISLAND) { front(h); } }); } host::wake(ISLAND);
    }
    pub fn shut(&mut self, give_back: bool) { if !self.isle.open { return; } self.isle.open = false; self.isle.by_hover = false; self.notice = None; if give_back && self.back_to != 0 { let b = self.back_to; defer(move || unsafe { if host::hwnd(ISLAND) == Some(GetForegroundWindow()) { let _ = SetForegroundWindow(HWND(b as _)); } }); } host::wake(ISLAND); }
    pub fn tell(&mut self, text: impl Into<String>, pose: Pose, good: bool, tab: usize, secs: f64) { if self.isle.open && self.isle.tab == tab { return; } self.notice = Some(Notice { text: text.into(), pose, until: host::time() + secs, tab, good, alarm: false }); host::wake(ISLAND); }

    /// What the closed island should show now.
    pub fn activity(&self, t: f64) -> (Activity, Option<Activity>) {
        let mut a = vec![]; if let Some(n) = &self.notice { a.push(if n.alarm { Activity::TimerDone } else { Activity::Notice }); }
        if self.agents.waiting().is_some() { a.push(Activity::AgentWaiting); } if self.drag || self.isle.caught > t { a.push(Activity::Drop); } if self.timers.list.iter().any(|x| x.running() || self.isle.open) { a.push(Activity::Timer); }
        if self.player().is_some_and(|p| p.playing) || self.music_until > t { a.push(Activity::Music); } if self.agents.working().is_some() { a.push(Activity::AgentWorking); } choose(&a)
    }

    // ---------------------------------------------------------------- music
    pub fn player(&self) -> Option<&Player> { self.players.iter().find(|p| Some(&p.app) == self.chosen.as_ref()).or_else(|| self.players.iter().find(|p| p.current && p.playing)).or_else(|| self.players.iter().find(|p| p.playing)).or_else(|| self.players.iter().find(|p| p.current)).or(self.players.first()) }
    pub fn song(&self) -> String { self.player().map_or(String::new(), |p| format!("{}\n{}", p.title, p.artist)) }
    pub fn bands(&self, dt: f32, want: bool) -> [f32; BANDS] { let on = want && self.set.react_to_sound && self.motion == Motion::Full; if self.demo { let t = host::time() as f32; return std::array::from_fn(|i| { let f = i as f32; if want { ((0.36 + 0.3 * (t * 2.1 + f * 0.55).sin() * (t * 1.3 + f * 0.21).sin() + (-(t * 1.27).fract() * 4.0).exp() * 0.42 * (1.0 - f / 40.0)) * (1.0 - f / 110.0)).max(0.0) } else { 0.0 } }); } self.ear.want(on); self.ear.bands(dt) }
    pub fn toggle_music(&mut self) { if let Some(p) = self.player() { let a = p.app.clone(); self.media.send(Do::Toggle(a)); } }
    /// Hops inside something long, such as a podcast.
    pub fn jump(&mut self, ms: i64) { let now = sys::now(); if let Some(p) = self.player() { let (a, to) = (p.app.clone(), (p.now(now) + ms).clamp(0, p.len)); self.isle.scrub = Some((to, host::time() + 1.2)); self.media.send(Do::Seek(a, to)); } }
    pub fn show_player(&mut self) { if self.demo { return; } if let Some(p) = self.player() { let a = p.app.clone(); self.hold = true; self.shut(false); defer(move || { sys::show_player(&a); }); } }
    fn ask_lyrics(&mut self) { if !self.set.lyrics || self.demo { return; } let Some(p) = self.player() else { return }; let k = self.song(); if self.lyrics.0 != k { let (t, a, l) = (p.title.clone(), p.artist.clone(), p.len); self.lyrics = (k.clone(), vec![]); net::lyrics(&self.bus, k, t, a, l); } }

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
            if self.set.sounds { sys::chime(); self.next_chime = t + 4.0; } self.isle.cheer(t);
            if self.isle.open && self.isle.tab == TAB_TIME { self.isle.said = Some((text, t + 6.0)); } else { self.notice = Some(Notice { text, pose: Pose::Celebrate, until: t + if rings { 60.0 } else { 9.0 }, tab: TAB_TIME, good: true, alarm: rings }); }
        } host::wake(ISLAND);
    }

    // ---------------------------------------------------------------- pouch
    pub fn add(&mut self, mut i: Item) { i.at = sys::now(); let id = self.pouch.add(i); self.no_thumb.remove(&id); self.pouch_dirty = true; host::wake(ISLAND); }
    pub fn save_pouch(&mut self) { self.pouch_dirty = true; }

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
    fn after(&mut self, a: After, agent: Agent) {
        match a {
            After::Asked => { self.isle.asked_at = host::time(); if self.set.sounds { sys::chime(); } }
            After::Finished => self.tell(format!("{} is done", agent.short()), Pose::Celebrate, true, TAB_AGENTS, 4.0),
            After::Failed => self.tell(format!("{} stopped", agent.short()), Pose::Idle, false, TAB_AGENTS, 4.0), After::Nothing => {}
        }
    }
    fn hook(&mut self, a: Agent, v: serde_json::Value, pids: Vec<u32>, window: isize, tx: Option<Sender<Reply>>, ask: u64) {
        let now = sys::now(); let tool = v["tool_name"].as_str().unwrap_or(""); let key = format!("{}:{}", a.id(), v["session_id"].as_str().unwrap_or("")); 
        // A second question replaces the first on screen, so the first goes back to its terminal.
        if tx.is_some() { if let Some(old) = self.agents.get(&key).and_then(|s| s.ask.as_ref().map(|a| a.id)) { if let Some((tx, _)) = self.replies.remove(&old) { let _ = tx.send(Reply::Terminal); } } }
        let r = self.agents.hook(a, &v, pids.first().copied().unwrap_or(0), ask, now);
        if let Some(tx) = tx { if agents::needs_terminal(tool) { let _ = tx.send(Reply::Terminal); if let Some(s) = self.agents.get(&key) { s.ask = None; } } else { self.replies.insert(ask, (tx, host::time())); } }
        if let Some(p) = pids.iter().find(|p| !self.isle.owners.get(&key).is_some_and(|o| o == *p) && is_agent(**p)).or_else(|| pids.iter().find(|p| self.isle.owners.get(&key) == Some(p))) { self.isle.owners.insert(key.clone(), *p); }
        if !pids.is_empty() { self.isle.windows.insert(key.clone(), (window, pids)); } if r == After::Asked { self.look_at(&key); } self.after(r, a);
    }
    /// Brings a new question forward, unless the person is already looking at one.
    fn look_at(&mut self, key: &str) { let busy = self.isle.agent.clone().is_some_and(|k| self.agents.get(&k).is_some_and(|s| s.ask.is_some())); if !busy { self.isle.agent = Some(key.into()); self.isle.new_agent = false; self.isle.read_at.jump(0.0); } }
    /// Closing a terminal ends the agent in it without a word, so look whether it is still there.
    fn closed_agents(&mut self) { let gone: Vec<String> = self.isle.owners.iter().filter(|(_, p)| !is_agent(**p)).map(|(k, _)| k.clone()).collect(); for k in gone { self.isle.owners.remove(&k); self.isle.windows.remove(&k); if let Some(a) = self.agents.get(&k).and_then(|s| s.ask.as_ref().map(|a| a.id)) { self.replies.remove(&a); } self.agents.list.retain(|s| s.key != k || s.ours); } }
    fn acp(&mut self, id: u64, s: Said) {
        let ask = self.fresh() | 1 << 40; let now = sys::now(); let Some(i) = self.acps.iter().position(|l| l.id == id) else { return }; let (key, agent) = (self.acps[i].key.clone(), self.acps[i].agent);
        let h = match s { Said::Line(v) => self.acps[i].hear(&v, ask), Said::Ended => { self.acps.remove(i); if let Some(s) = self.agents.get(&key) { s.ours = false; s.ask = None; if s.state != State::Done { s.state = State::Error; s.summary = format!("{} closed before it finished.", agent.name()); self.after(After::Failed, agent); } } return; } };
        for h in h {
            let Some(s) = self.agents.get(&key) else { return }; s.touched = now; let mut set = |st: State, t: String| { if s.state != st { s.since = now; } s.state = st; if !t.is_empty() { s.summary = t; } };
            let r = match h {
                Happened::Ready => { set(State::Thinking, "Thinking".into()); After::Nothing } Happened::Text => { set(State::Working, String::new()); After::Nothing } Happened::Tool(t) => { if s.ask.is_none() { set(if t == "Thinking" { State::Thinking } else { State::Working }, t); } After::Nothing }
                Happened::Asked(a) => { set(State::Waiting, a.title.clone()); s.ask = Some(a); After::Asked } Happened::Finished => { set(State::Done, "Finished".into()); s.ask = None; After::Finished }
                Happened::Failed(e) => { set(State::Error, e); After::Failed } Happened::NeedsSignIn => { set(State::Error, format!("Sign in first: run `{}` in a terminal.", agent.id())); After::Failed }
            }; if r == After::Asked { self.look_at(&key); } self.after(r, agent);
        }
    }

    // ---------------------------------------------------------------- events
    fn weather_check(&mut self, t: f64) { if self.set.weather && t - self.weather_at > 1200.0 { if let Some(at) = self.set.city_at { self.weather_at = t; net::weather(&self.bus, at, self.set.fahrenheit); } } }
    fn poll(&mut self) {
        while let Ok(e) = self.rx.try_recv() {
            match e {
                Event::Media(mut p) => {
                    // Browsers drop out for a moment between two songs. Keep showing the last one meanwhile.
                    if let Some(cur) = self.player().cloned() { p.retain(|q| q.app != cur.app || !q.title.is_empty()); if p.iter().any(|q| q.app == cur.app) { self.gone = None; } else if !p.iter().any(|q| q.playing) { let t = host::time(); if t < self.gone.get_or_insert((cur.app.clone(), t + 2.5)).1 { p.insert(0, cur); } } else { self.gone = None; } }
                    let (was, on) = (self.song(), self.player().is_some_and(|p| p.playing)); self.players = p; if self.chosen.as_ref().is_some_and(|c| !self.players.iter().any(|p| &p.app == c)) { self.chosen = None; }
                    if on && !self.player().is_some_and(|p| p.playing) { self.music_until = host::time() + 4.0; } if self.song() != was { self.ask_lyrics(); }
                }
                Event::Voices(v) => self.voices = v,
                Event::Lyrics(k, l) => if self.lyrics.0 == k { self.lyrics.1 = l; }, Event::Weather(w) => self.weather = Some(w),
                Event::City(c) => { self.prefs.looking = false; match c { Some((n, a, b)) => { self.set.city = n.clone(); self.prefs.city = n; self.set.city_at = Some((a, b)); self.set.weather = true; self.prefs.city_bad = false; self.changed(); self.weather_check(host::time()); } None => self.prefs.city_bad = true } }
                Event::Drag(on) => { self.drag = on; }
                Event::Dropped(i) => { self.drag = false; self.catch = false; if let Some(i) = i { self.isle.caught = host::time() + 0.5; self.isle.open_after_catch = true; self.add(i); } }
                Event::Hook(a, v, p, w, tx, ask) => self.hook(a, v, p, w, tx, ask),
                Event::HookGone(ask) => { self.replies.remove(&ask); for s in &mut self.agents.list { if s.ask.as_ref().is_some_and(|a| a.id == ask) { s.ask = None; s.state = State::Working; } } }
                Event::Acp(id, s) => self.acp(id, s),
                Event::Command(c) => self.command(&c),
            }
        } host::wake(ISLAND); if host::hwnd(SETTINGS).is_some() { host::wake(SETTINGS); }
    }
    /// The player really is gone.
    pub fn let_go(&mut self, t: f64) -> Option<f64> { let (app, at) = self.gone.clone()?; if t < at { return Some(at - t); } self.gone = None; if self.player().is_some_and(|p| p.playing) { self.music_until = t + 1.0; } self.players.retain(|p| p.app != app); None }
    fn command(&mut self, c: &str) {
        let (a, rest) = c.split_once(' ').unwrap_or((c, "")); let t = host::time();
        match a { "open" => { let tab = self.best_tab(); self.open(tab, t) } "settings" => defer(|| prefs::open()), "timer" => { if self.typed(rest) { self.open(TAB_TIME, t); } } "quit" => self.quit(), _ => {} }
    }
    pub fn quit(&mut self) { self.save_now(); self.acps.clear(); for (_, (tx, _)) in self.replies.drain() { let _ = tx.send(Reply::Terminal); } defer(sys::untray); host::quit(); }
    fn save_now(&mut self) { if self.pouch_dirty && !self.demo { self.pouch_dirty = false; clip::save(&self.pouch); } }
    /// The tab that fits what is going on.
    pub fn best_tab(&self) -> usize { match self.activity(host::time()).0 { Activity::TimerDone | Activity::Timer => TAB_TIME, Activity::AgentWaiting | Activity::AgentWorking => TAB_AGENTS, Activity::Drop => TAB_POUCH, Activity::Music => 0, Activity::Notice => self.notice.as_ref().map_or(TAB_HOME, |n| n.tab), Activity::Rest => if self.player().is_some() && self.isle.tab == 0 { 0 } else { self.isle.tab } } }

    fn second(&mut self, h: HWND) {
        let t = host::time(); if !self.players.is_empty() && self.media.stuck() { self.players.clear(); self.gone = None; host::wake(ISLAND); } self.check_timers(); self.save_now(); let l = sys::local(); let m = l.m; let mut draw = self.isle.open || host::hwnd(SETTINGS).is_some();
        if m != self.minute { self.minute = m; draw = true; self.agents.tidy(sys::now()); self.closed_agents(); if m % 10 == 0 && self.pouch.expire(sys::now(), self.set.clipboard_days) { self.pouch_dirty = true; } let d = l.day(); let n = self.todos.len(); self.todos.retain(|x| !x.done || x.day == d); if n != self.todos.len() { self.save_todos(); } }
        if self.isle.open { self.mic = sys::mic_muted(); self.weather_check(t); } if host::hwnd(SETTINGS).is_some() { self.usage.read(); }
        if let Some(n) = &self.notice { if n.until < t { self.notice = None; draw = true; } else if n.alarm && self.set.sounds && t > self.next_chime { self.next_chime = t + 4.0; sys::chime(); } }
        // An unanswered question goes back to the terminal, so nobody sits waiting there for Kelp.
        let old: Vec<u64> = self.replies.iter().filter(|(_, (_, at))| t - at > 150.0).map(|r| *r.0).collect(); for a in old { if let Some((tx, _)) = self.replies.remove(&a) { let _ = tx.send(Reply::Terminal); } for s in &mut self.agents.list { if s.ask.as_ref().is_some_and(|x| x.id == a) { s.ask = None; s.summary = "Waiting in the terminal".into(); } } draw = true; }
        let full = self.set.hide_in_fullscreen && sys::full_screen(h); if full != self.full { self.full = full; if full { self.shut(false); } defer(move || host::show(ISLAND, !full)); } if draw { host::wake(ISLAND); if host::hwnd(SETTINGS).is_some() { host::wake(SETTINGS); } }
    }
    /// Follows a held mouse button, in case it is carrying a file towards the top of the screen.
    fn follow(&mut self, h: HWND) {
        unsafe {
            let held = GetAsyncKeyState(if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON.0 } else { VK_LBUTTON.0 } as i32) < 0; let mut p = Default::default(); let _ = GetCursorPos(&mut p); let (s, k) = host::screen(); let mid = match self.set.place { Place::Centre => (s.left + s.right) as f32 / 2.0, Place::Left => s.left as f32 + 364.0 * k, Place::Right => s.right as f32 - 364.0 * k };
            let near = held && !self.isle.open && ((p.x as f32 - mid) / k).abs() < 300.0 && ((p.y - s.top) as f32) < 84.0 * k && p.y >= s.top; if near != self.catch && !self.drag { self.catch = near; host::wake(ISLAND); } if !held { let _ = KillTimer(Some(h), 2); if self.catch { self.catch = false; host::wake(ISLAND); } }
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
    fn frame(&mut self, win: Name, ui: &mut Ui) -> (f32, f32, f32, f32) { if win == ISLAND { self.island(ui) } else { self.prefs(win, ui); (0.0, 0.0, 0.0, 0.0) } }
    fn any(&mut self) -> &mut dyn std::any::Any { self }
    fn still(&self) -> bool { self.motion == Motion::Still }
    fn closed(&mut self, win: Name) { if win == prefs::WELCOME { self.set.set_up = true; self.changed(); } defer(move || host::close(win)); }
    fn message(&mut self, win: Name, h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<isize> {
        if win != ISLAND { return None; } let t = host::time();
        match msg {
            crate::bus::POLL => { self.poll(); Some(0) }
            WM_TIMER => { match wp.0 { 1 => self.second(h), 2 => self.follow(h), 3 => { self.check_timers(); self.save_timers(); } _ => return None } Some(0) }
            WM_CLIPBOARDUPDATE => { if self.set.clipboard && !self.clipboard_paused { let skip = self.set.clipboard_skip_apps.clone(); if let Some(i) = clip::read(h, &skip) { self.add(i); } } Some(0) }
            WM_HOTKEY => { if self.isle.open { self.shut(true); } else { let b = self.best_tab(); self.open(b, t); self.isle.by_key = true; } Some(0) }
            WM_ACTIVATE => { if wp.0 & 0xFFFF == 0 && !self.hold && self.isle.open { self.back_to = 0; self.shut(false); } self.hold = false; None }
            WM_POWERBROADCAST => { self.power = sys::power(); self.think_motion(); self.check_timers(); host::wake(ISLAND); None }
            WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE => { self.think_motion(); self.place(); None }
            WM_ENDSESSION => { self.save_now(); None }
            sys::TRAY => { match lp.0 as u32 & 0xFFFF { WM_LBUTTONUP => { let b = self.best_tab(); self.open(b, t); } WM_RBUTTONUP => { let paused = self.clipboard_paused; defer(move || { let m = sys::menu(h, &[("Open Kelp", false), ("Settings", false), ("", false), ("Pause clipboard history", paused), ("", false), ("Quit Kelp", false)]); with(move |k| match m { Some(0) => { let b = k.best_tab(); k.open(b, host::time()) } Some(1) => defer(|| prefs::open()), Some(3) => k.clipboard_paused = !k.clipboard_paused, Some(5) => k.quit(), _ => {} }); }); } _ => {} } Some(0) }
            _ => None,
        }
    }
}
/// Reaches this app from deferred work.
pub fn with(f: impl FnOnce(&mut Kelp)) { host::with_app(|a| if let Some(k) = a.any().downcast_mut::<Kelp>() { f(k) }); }
