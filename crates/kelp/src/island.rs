//! The island: its sizes, how it moves between them, and what each one shows.
use kelp_core::settings::Theme;
use crate::{app::{Anchor, Kelp}, bus::Event, media::{Art, Do}, panels, sys};
use kelp_core::{activity::Activity, clock, settings::{Motion, OwnScene}, spring::{clamp01, Feel, Spring, DRIFT, SETTLE, SURFACE}, timers::Kind};
use kelp_ui::{gfx::key, host::defer, icons::{self, Icon}, record::{self, Forest, Record}, sprites::{self, Sheet}, stage::Stage, host, theme::*, ui::{id, Cursor, Role, STRONG}, Font, Key, Style, Ui};
use std::{collections::HashMap, sync::Arc};

/// The drawing area, and the line everything is centred on.
pub const W: f32 = 820.0;
pub const H: f32 = 270.0;
pub const CX: f32 = 410.0;
pub const OPEN_H: f32 = 236.0;
pub const TAB_POUCH: usize = 1;
pub const TAB_TIME: usize = 2;
pub const TAB_AGENTS: usize = 3;
pub const TAB_HOME: usize = 4;
pub const TAB_SHOT: usize = 5;
pub const TAB_NOTES: usize = 6;
/// Widgets people added come after Kelp's own tabs.
pub const TAB_OWN: usize = 7;
pub const TABS: usize = TAB_OWN + crate::own::MOST;
/// The tabs that can change places, in the order `settings::TABS` names them. Notifications sit on the other side, behind the bell.
pub const MOVABLE: [usize; TAB_OWN - 1] = [0, TAB_POUCH, TAB_SHOT, TAB_TIME, TAB_AGENTS, TAB_HOME];
/// A tab on its way to another place.
pub struct Haul { pub tab: usize, /** Its left side when it was taken hold of. */ pub from: f32, pub moved: bool }
/// Follows the hand closely while the island is carried.
const HAND: Feel = Feel { k: 1400.0, z: 1.0 };
const DETAIL: Style = Style::new(Font::Text, 12.0);
pub const TIME: Style = Style::new(Font::Time, 12.0);

const REST: usize = 0; const MUSIC: usize = 1; const TIMER: usize = 2; const WAIT: usize = 3; const WORK: usize = 4; const NOTE: usize = 5; const DROP: usize = 6; const OPEN: usize = 7;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose { Idle, Celebrate, Wave }

/// What Pebble is doing in one place, and since when.
pub struct Act { name: &'static str, since: f64, seen: f64 }
pub struct Bubble { x: f32, y: f32, r: f32, v: f32, p: f32 }
pub struct Isle {
    pub open: bool, pub by_hover: bool, pub by_key: bool, pub tab: usize, pub opened_at: f64, pub asked_at: f64, pub answered: Option<(bool, f64)>, pub caught: f64, pub open_after_catch: bool, cheer: f64,
    view: usize, fade: [f32; 8], w: Spring, h: Spring, r: Spring, pub openk: Spring, sat: Spring, hover_at: Option<f64>, away_at: Option<f64>,
    pub viz: usize, vz: [Spring; 3], pub rec: Record, /** Where the needle rests, as a share of the record. */ arm: Spring, pub stage: Option<Stage>, pub grain: f32, /** The own picture that is being read, and the one that could not be. */ pub scene_wait: u64, pub scene_bad: u64, /** The scene of this song, when every song has its own. */ pub tour: Option<(Theme, String)>, /** The sleeve: its middle, width, height and corner. It travels between pill and panel. */ dx: Spring, dy: Spring, ds: Spring, dh: Spring, dr: Spring, forest: Forest, song: String, swap: Option<f64>, pub dir: f32, cover: Option<Arc<Art>>, old: Option<Arc<Art>>, mixed: f32, song_at: f64, pub accent: Colour, tint: Colour, acts: HashMap<&'static str, Act>, pub mixer: bool, pub voice_at: usize, pub loud: Option<f32>, pub scrub: Option<(i64, f64)>, pub grab: Option<f32>, pub line: Spring,
    /** Where the middle and the top are, in screen pixels. */ mx: Spring, my: Spring, /** 0 while it hangs from the edge, 1 once it floats. */ free: Spring, /** Where it was taken hold of. */ pub carry: Option<(f32, f32)>, carried: bool, pub leaving: Option<f64>, pub pick: Option<usize>, pub to_find: bool, pub note_at: usize, pub flash: f64, pub seen: u64, detail: String,
    /** The tabs from left to right. */ pub order: Vec<usize>, pub haul: Option<Haul>, tabs: [f32; TABS], tabx: [Spring; TABS], sea: Vec<f32>, seav: Vec<f32>, level: Spring, bub: Vec<Bubble>, seed: u32,
    words: [String; 8], clocks: String,
    pub filter: usize, pub find: String, pub scroll: Spring, pub copied: Option<(u64, f64)>, pub said: Option<(String, f64)>, pub typing: String, pub typo: bool, pub todo: String, pub todo_at: usize,
    pub agent: Option<String>, pub new_agent: bool, /** Showing how much of each plan is left. */ pub meters: bool, pub which: usize, pub folder: String, pub task: String, pub trouble: String, pub reply: String, /** The process each agent runs in. */ pub owners: HashMap<String, u32>, pub windows: HashMap<String, (isize, Vec<u32>)>, pub read_at: Spring, pub list_at: usize, pub muted: Option<bool>,
}
impl Isle {
    pub fn new(set: &kelp_core::settings::Settings) -> Isle {
        let s = |x, f| Spring::new(x, f); let viz = set.viz as usize; let mut vz = [s(0.0, SETTLE); 3]; vz[viz].jump(1.0); let mut fade = [0.0; 8]; fade[REST] = 1.0;
        Isle { open: false, by_hover: false, by_key: false, tab: TAB_HOME, opened_at: -9.0, asked_at: -9.0, answered: None, caught: -9.0, open_after_catch: false, cheer: -9.0, view: REST, fade, w: s(60.0, SURFACE), h: s(0.0, SURFACE), r: s(15.0, SURFACE), openk: s(0.0, SETTLE), sat: s(0.0, SETTLE), hover_at: None, away_at: None,
            viz, vz, rec: Record::default(), arm: s(1.18, SETTLE), stage: None, grain: 0.8, scene_wait: 0, scene_bad: 0, tour: None, dx: s(-74.0, SURFACE), dy: s(19.0, SURFACE), ds: s(0.0, SURFACE), dh: s(0.0, SURFACE), dr: s(8.0, SURFACE), forest: Forest::default(), song: String::new(), swap: None, dir: 1.0, cover: None, old: None, mixed: 1.0, song_at: -9.0, accent: GOLD, tint: MINT, acts: HashMap::new(), mixer: false, voice_at: 0, loud: None, scrub: None, grab: None, line: s(0.0, SURFACE),
            mx: s(0.0, SURFACE), my: s(0.0, SURFACE), free: s(0.0, SETTLE), carry: None, carried: false, leaving: None, pick: None, to_find: false, note_at: 0, flash: -9.0, seen: 0, detail: String::new(),
            order: MOVABLE.to_vec(), haul: None, tabs: [0.0; TABS], tabx: [s(0.0, Feel { k: 300.0, z: 0.74 }); TABS], sea: vec![0.0; 86], seav: vec![0.0; 86], level: s(0.0, DRIFT), bub: vec![], seed: 7, words: Default::default(), clocks: String::new(),
            filter: 0, find: String::new(), scroll: s(0.0, SETTLE), copied: None, said: None, typing: String::new(), typo: false, todo: String::new(), todo_at: 0, agent: None, new_agent: false, meters: false, which: 0, folder: std::env::var("KELP_TEST_FOLDER").unwrap_or_default(), task: String::new(), trouble: String::new(), reply: String::new(), owners: HashMap::new(), windows: HashMap::new(), read_at: s(0.0, SETTLE), list_at: 0, muted: None }
    }
    pub fn show(&mut self, tab: usize, t: f64) { if !self.open { self.open = true; self.opened_at = t; self.tabs = [0.0; TABS]; self.tabs[tab] = 1.0; for x in &mut self.tabx { x.jump(0.0); } self.tab = tab; self.by_key = false; self.agent = None; self.new_agent = false; self.mixer = false; self.read_at.jump(0.0); } else { self.turn(tab); } }
    /// Puts it somewhere at once.
    pub fn settle(&mut self, a: Anchor) { self.mx.jump(a.mid); self.my.jump(a.top); self.free.jump(a.free as u8 as f32); }
    /// Where a tab sits, counted from the left.
    pub fn seat(&self, tab: usize) -> usize { self.order.iter().position(|t| *t == tab).unwrap_or(self.order.len()) }
    /// Puts a tab in another seat. The ones in between make room.
    pub fn reseat(&mut self, tab: usize, to: usize) -> bool { let from = self.seat(tab); if from == to || from.max(to) >= self.order.len() { return false; } if from < to { self.order[from..=to].rotate_left(1); } else { self.order[to..=from].rotate_right(1); } true }
    pub fn turn(&mut self, tab: usize) { if tab == self.tab { return; } self.leaving = None; if tab != TAB_POUCH { self.pick = None; } let d = if self.seat(tab) > self.seat(self.tab) { 1.0 } else { -1.0 }; self.tabx[self.tab].aim(-18.0 * d); self.tabx[tab].jump(26.0 * d).aim(0.0); self.tab = tab; self.answered = None; }
    pub fn splash(&mut self, x: f32, f: f32) { for i in -5i32..=5 { let k = (x / 8.0).round() as i32 + i; if (0..86).contains(&k) { self.seav[k as usize] += f * (1.0 - i.abs() as f32 / 6.0); } } }
    fn rnd(&mut self) -> f32 { self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345); ((self.seed >> 8) & 0xFFFF) as f32 / 65_536.0 }
    pub fn bubbles(&mut self, x: f32, n: usize) { for _ in 0..n { let b = Bubble { x: x + (self.rnd() - 0.5) * 110.0, y: 220.0 + self.rnd() * 24.0, r: 1.5 + self.rnd() * 4.0, v: 45.0 + self.rnd() * 80.0, p: self.rnd() * 6.0 }; self.bub.push(b); } }
    pub fn cheer(&mut self, t: f64) { self.cheer = t + 3.2; if self.open { self.bubbles(330.0, 26); self.splash(310.0, 260.0); } }
    pub fn tabs_at(&self, i: usize) -> (f32, f32) { (self.tabs[i], self.tabx[i].x) }
    /// Looks once, because it searches the whole path.
    pub fn has(&self, a: kelp_core::agents::Agent) -> bool { thread_local!(static HAVE: [bool; 4] = kelp_core::agents::Agent::ALL.map(crate::acp::installed)); HAVE.with(|h| h[kelp_core::agents::Agent::ALL.iter().position(|x| *x == a).unwrap_or(0)]) }
    pub fn cover_wide(&self) -> bool { self.cover.as_ref().is_some_and(|a| a.wide()) }
    pub fn cheering(&self, t: f64) -> bool { self.cheer > t }
}

impl Kelp {
    pub fn island(&mut self, ui: &mut Ui) -> (f32, f32, f32, f32) {
        let (t, dt) = (ui.t, ui.dt); self.next_notice(t); self.carry(ui); if self.isle.open_after_catch && t >= self.isle.caught { self.isle.open_after_catch = false; self.isle.filter = 0; self.isle.find.clear(); self.isle.scroll.jump(0.0); self.open(TAB_POUCH, t); }
        let (act, second) = self.activity(t); let view = if self.isle.open { OPEN } else { match act { Activity::TimerDone | Activity::Notice => NOTE, Activity::AgentWaiting => WAIT, Activity::Drop => DROP, Activity::Timer => TIMER, Activity::Music => MUSIC, Activity::AgentWorking => WORK, Activity::Rest => REST } };
        let (w, h, r) = self.size(ui, view); let still = ui.still; let full = self.motion == Motion::Full; let s = &mut self.isle;
        if view != s.view || w != s.w.to || h != s.h.to { let f = if w >= s.w.to { SURFACE } else { SETTLE }; s.w.aim_with(w, f); s.h.aim_with(h, f); s.r.aim_with(r, f); s.openk.aim_with((view == OPEN) as u8 as f32, if view == OPEN { SURFACE } else { SETTLE }); s.view = view; }
        // The cover in the pill and the cover in the panel are the same object. It travels.
        let has = !self.players.is_empty(); let record = self.set.record; let playing = self.player().is_some_and(|p| p.playing); let s = &mut self.isle; let (big, small) = (view == OPEN && s.tab == 0 && has, view == MUSIC); let f = if big { SURFACE } else { SETTLE }; let wide = s.cover.as_ref().is_some_and(|a| a.wide());
        let to = if big { if wide { (-209.0, 131.0, 214.0, 120.0, 14.0) } else { (-241.0, 131.0, 150.0, 150.0, 16.0) } } else if small { (-w / 2.0 + 22.0, 19.0, 26.0, 26.0, 8.0) } else { (s.dx.to, s.dy.to, 0.0, 0.0, 8.0) };
        // With no pill to come from, it grows in its place.
        if (big || small) && s.ds.x < 2.0 { s.dx.jump(to.0); s.dy.jump(to.1); s.ds.jump(to.2 * 0.82); s.dh.jump(to.3 * 0.82); s.dr.jump(to.4); } for (x, to) in [(&mut s.dx, to.0), (&mut s.dy, to.1), (&mut s.ds, to.2), (&mut s.dh, to.3), (&mut s.dr, to.4)] { if x.to != to { x.aim_with(to, f); } }
        // The record comes out once the sleeve has arrived, and goes back in for a pause or a new song.
        let out = big && playing && record && !wide && s.swap.is_none() && s.ds.x > 120.0; s.rec.out.aim_with(out as u8 as f32, if out { Feel { k: 120.0, z: 0.8 } } else { SETTLE }); if !s.rec.out.still() { ui.animate(); }
        for (i, v) in s.vz.iter_mut().enumerate() { v.aim((i == s.viz) as u8 as f32); }
        let has_sat = second.is_some() && view != OPEN; s.sat.aim_with(has_sat as u8 as f32, if has_sat { SURFACE } else { SETTLE });
        for x in [&mut s.w, &mut s.h, &mut s.r, &mut s.openk, &mut s.sat, &mut s.dx, &mut s.dy, &mut s.ds, &mut s.dh, &mut s.dr, &mut s.line, &mut s.scroll, &mut s.read_at, &mut s.arm, &mut s.mx, &mut s.my, &mut s.free].into_iter().chain(&mut s.vz).chain(&mut s.tabx) { if still { let to = x.to; x.jump(to); } else { x.step(dt); if !x.still() { ui.animate(); } } }
        // Old contents leave quickly, new ones wait a beat and arrive.
        let busy = s.fade.iter().enumerate().any(|(i, f)| i != view && *f > 0.35);
        for (i, f) in s.fade.iter_mut().enumerate() { let to = (i == view) as u8 as f32; if *f != to { *f = if still { to } else if i == view { if busy { *f } else { (*f + dt / 0.17).min(1.0) } } else { (*f - dt / 0.09).max(0.0) }; ui.animate(); } }
        let busy = s.tabs.iter().enumerate().any(|(i, f)| i != s.tab && *f > 0.3); for (i, f) in s.tabs.iter_mut().enumerate() { let to = (i == s.tab) as u8 as f32; if *f != to { *f = if still { to } else if i == s.tab { if busy { *f } else { (*f + dt / 0.2).min(1.0) } } else { (*f - dt / 0.11).max(0.0) }; ui.animate(); } }

        if !self.demo { let k = self.anchor.k; let s = &self.isle; ui.origin = Some(((s.mx.x - CX * k).round() as i32, s.my.x.round() as i32)); if k != ui.p.scale { defer(move || kelp_ui::host::place(crate::app::ISLAND, (0, 0), k)); } }
        self.follow_song(t, dt, ui); let s = &self.isle;
        // Touching the closed island.
        let (pw, ph) = (s.w.x, s.h.x); let mut hover = false; let mut press = 0.0;
        if view != OPEN && s.fade[OPEN] < 0.5 {
            let name = self.isle.words[view].clone(); let away = view == NOTE && ui.hit(id("dismiss"), Role::Button, "Dismiss", CX + pw / 2.0 - 40.0, 0.0, 40.0, ph).click; if away { self.dismiss(); ui.animate(); } let label = if name.is_empty() { "Open Kelp".to_string() } else { format!("Kelp: {name}") }; let hit = ui.hit(id("pill"), Role::Button, &label, CX - pw / 2.0, 0.0, pw, ph + 2.0); hover = hit.hover; if hover && view == NOTE { if let Some(n) = self.notice.as_mut().filter(|n| !n.alarm) { n.until = n.until.max(t + 1.2); } } if let Some(d) = hit.drag.filter(|d| d.0.hypot(d.1) > 5.0 && self.isle.carry.is_none()) { self.lift(ui, d); } press = ui.spring(id("pill"), 0, hit.down as u8 as f32, kelp_core::spring::NUDGE);
            if hit.click && !away && !self.isle.carried { let b = if let Some(n) = self.notice.take() { n.tab } else { self.best_tab() }; self.open(b, t); }
            if hit.right { if let Some(h) = kelp_ui::host::hwnd(crate::app::ISLAND) { defer(move || unsafe { let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(Some(h), sys::TRAY, Default::default(), windows::Win32::Foundation::LPARAM(0x0205)); }); } }
        }
        self.hover_open(t, hover, ui); let swell = ui.spring(id("pill"), 1, (hover && view != DROP) as u8 as f32, SURFACE) * 8.0;
        let s = &self.isle; let (pw, ph, pr) = ((s.w.x + swell - press * 10.0).max(0.0), (s.h.x + swell * 0.3 - press * 1.5).max(0.0), s.r.x); let o = clamp01(s.openk.x);

        // ---- drawing
        let see = (view == MUSIC && full) || (view == OPEN && s.tab == 0); let b = self.bands(dt, see && playing && !self.full); let heard = b.iter().any(|v| *v > 0.0);
        let wide = if self.anchor.free { 150.0 } else { 300.0 }; if self.catch && view != OPEN { ui.p.rect(CX - wide, 0.0, wide * 2.0, 84.0, Colour::hex(0).a(1.0 / 255.0)); }
        let mut right = CX + pw / 2.0; if self.isle.sat.x > 0.01 { right = self.satellite(ui, second, pw, playing); }
        let Some(shape) = ui.p.island(CX, pw, ph, pr, clamp01(self.isle.free.x)) else { return (0.0, 0.0, 1.0, 1.0) }; ui.p.fill(&shape, SLATE); ui.p.save(); ui.p.clip_shape(&shape);
        if o > 0.01 { self.open_back(ui, &b, ph, o, playing); }
        for v in [REST, MUSIC, TIMER, WAIT, WORK, NOTE, DROP] { let a = self.isle.fade[v]; if a > 0.01 { ui.p.save(); ui.p.fade(a); ui.p.zoom_at(CX, 19.0, 0.96 + 0.04 * a); self.pill(ui, v, &b, playing); ui.p.restore(); } }
        self.sleeve(ui, &b, o); self.float_bubbles(ui, ph, dt);
        if o > 0.01 { let a = self.isle.fade[OPEN]; let live = ui.live; ui.live = view == OPEN && a > 0.5; ui.p.save(); ui.p.translate(CX - 340.0, 0.0); ui.p.fade(a); if a > 0.01 { panels::open(self, ui, &b); } ui.p.restore(); ui.live = live; }
        ui.p.restore(); let free = clamp01(self.isle.free.x * 2.0 - 1.0); if free > 0.0 { ui.p.save(); ui.p.fade(free); ui.p.trace(&shape, 1.5, FOG.a(0.22)); ui.p.restore(); }
        if self.isle.carry.is_some() { ui.cursor = Cursor::Grab; }

        // ---- when to draw again
        if see && full && (playing || heard) { // Steady motion needs no more than about 60 frames. Openings, drags and scratches still get every one.
            if view == OPEN { ui.later(sys::beat()); } else { ui.later(1.0 / 30.0); } } if self.isle.rec.moving() && !still { ui.animate(); }
        if let Some(left) = self.let_go(t) { ui.later(left as f32 + 0.02); } if self.music_until > t { ui.later((self.music_until - t) as f32 + 0.02); } if let Some(n) = &self.notice { ui.later((n.until - t).max(0.02) as f32); } if self.isle.caught > t { ui.later((self.isle.caught - t) as f32 + 0.01); }
        self.keys(ui); if self.cam.is_some() && !(self.isle.open && self.isle.tab == TAB_SHOT) { self.cam = None; }
        if self.catch && view != OPEN { return (CX - wide, 0.0, wide * 2.0, 84f32.max(ph + 1.0)); } let l = CX - pw / 2.0 - 15.0; (l, 0.0, (right + 15.0 - l).max(1.0), (if self.isle.sat.x > 0.01 { ph.max(46.0) } else { ph } + 1.0).max(1.0))
    }

    /// Takes hold of the island, to carry it somewhere else. `gone` is how far the pointer has already moved.
    pub fn lift(&mut self, ui: &mut Ui, gone: (f32, f32)) { let (x, y) = self.hand(); let (x, y) = (x - gone.0 * ui.p.scale, y - gone.1 * ui.p.scale); let s = &mut self.isle; s.carry = Some((x - s.mx.x, y - s.my.x)); s.carried = true; s.hover_at = None; s.by_hover = false; ui.animate(); }
    /// Where the pointer is, in screen pixels.
    fn hand(&self) -> (f32, f32) { let p = sys::pointer(); (p.0 as f32, p.1 as f32) }
    /// Moves it along, hangs it up near the top edge, and remembers the place when it is let go.
    fn carry(&mut self, ui: &mut Ui) {
        if ui.i.pressed { self.isle.carried = false; }
        if let Some(g) = self.isle.carry {
            let (x, y) = self.hand(); let (s, k) = kelp_ui::host::screen_at(x as i32, y as i32); self.anchor = Anchor::carried(x - g.0, y - g.1, s, k); ui.animate();
            if !ui.i.down { self.isle.carry = None; let a = self.anchor; let main = kelp_ui::host::screen().0; if a.centred() && a.s == main { self.set.spot = None; self.set.place = kelp_core::settings::Place::Centre; } else { self.set.spot = Some((a.mid as i32, a.top as i32)); } self.changed(); }
        }
        let (a, s) = (self.anchor, &mut self.isle); let (x, y) = if s.open { a.open() } else { (a.mid, a.top) }; let f = if s.carry.is_some() { HAND } else { SURFACE }; if s.mx.to != x { s.mx.aim_with(x, f); } if s.my.to != y { s.my.aim_with(y, f); } let free = a.free as u8 as f32; if s.free.to != free { s.free.aim_with(free, SETTLE); }
    }

    fn size(&mut self, ui: &mut Ui, v: usize) -> (f32, f32, f32) {
        let now = sys::now(); let s = &mut self.isle;
        let fit = |ui: &mut Ui, words: &str, extra: f32, least: f32| ((ui.p.width(words, STRONG) + extra).clamp(least, 340.0) / 2.0).ceil() * 2.0;
        match v {
            REST => (140.0, 30.0, 15.0), OPEN => (680.0, OPEN_H, 32.0), DROP => (262.0, 64.0, 26.0),
            MUSIC => { if let Some(p) = self.players.iter().find(|p| p.playing).or(self.players.first()) { s.words[MUSIC] = p.title.clone(); } let pal = self.set.pebble; let w = ui.p.width(&s.words[MUSIC], STRONG).clamp(40.0, if pal { 110.0 } else { 120.0 }); (((w + if pal { 142.0 } else { 100.0 }) / 2.0).ceil() * 2.0, 38.0, 19.0) }
            TIMER => { if let Some(x) = self.timers.main(now) { s.words[TIMER] = x.name.clone(); s.clocks = clock(x.value(now) + if x.kind == Kind::Stopwatch { 0 } else { 999 }); } let c = ui.p.width(&s.clocks, TIME); (fit(ui, &s.words[TIMER], 94.0 + c, 160.0), 38.0, 19.0) }
            WAIT => { if let Some(a) = self.agents.waiting() { s.words[WAIT] = format!("{} needs an answer", a.agent.short()); } (fit(ui, &s.words[WAIT], 99.0, 200.0), 38.0, 19.0) }
            WORK => { if let Some(a) = self.agents.working() { s.words[WORK] = a.agent.short().into(); s.clocks = clock(now - a.since); } let c = ui.p.width(&s.clocks, TIME); (fit(ui, &s.words[WORK], 94.0 + c, 160.0), 38.0, 19.0) }
            _ => { if let Some(n) = &self.notice { s.words[NOTE] = n.text.clone(); s.detail = n.detail.clone(); } let w = fit(ui, &s.words[NOTE], 106.0, 160.0); if s.detail.is_empty() { (w, 38.0, 19.0) } else { let d = ui.p.width(&s.detail, DETAIL); (((d + 106.0).clamp(w, 360.0) / 2.0).ceil() * 2.0, 54.0, 22.0) } }
        }
    }

    /// Picks what Pebble does in one place: `first` once, then `main`, and `first` again after every `rounds` of `main`.
    pub fn act(&mut self, ui: &mut Ui, at: &'static str, first: Option<&'static Sheet>, main: &'static Sheet, rounds: u32) -> (&'static Sheet, f64, f64) {
        if self.motion != Motion::Full && !self.isle.open || ui.still { return (main, 0.0, 9.0); } let t = ui.t; let a = self.isle.acts.entry(at).or_insert(Act { name: main.name, since: t, seen: t }); if a.name != main.name || t - a.seen > 0.6 { *a = Act { name: main.name, since: t, seen: t }; } a.seen = t; let age = t - a.since;
        let (s, u) = match first { Some(f) => { let u = if rounds > 0 { age % (f.secs() + main.secs() * rounds as f64) } else { age }; if u < f.secs() { (f, u) } else { (main, u - f.secs()) } } None => (main, age) }; let f = s.fps as f64; ui.later(((1.0 - (u * f).fract()) / f) as f32 + 0.002); (s, u, age)
    }
    /// Pebble's head and shoulders in a pill, popping up from below, or an icon for people who keep Pebble away.
    fn face(&mut self, ui: &mut Ui, x: f32, at: &'static str, first: Option<&'static Sheet>, main: &'static Sheet, rounds: u32, hop: bool, i: &'static Icon, c: Colour, tall: f32) {
        if !self.set.pebble { ui.p.icon(i, x + 21.0, tall / 2.0, 18.0, c); return; } let (s, t, age) = self.act(ui, at, first, main, rounds); let s = s.little(); let size = ui.p.crisp(0.8); let mut low = tall - 34.0 + (48.0 - 8.0 * (s.h < 40) as u8 as f32) * size;
        if age < 1.3 && !ui.still && self.motion == Motion::Full { let u = age as f32; low += 34.0 * (-u * 13.0).exp() * (1.0 - u * 9.0); if hop && u > 0.2 { low -= ((u - 0.2) * 8.6).sin().abs() * 8.0 * (1.25 - u).max(0.0); } ui.animate(); }
        ui.p.save(); ui.p.clip(x - 4.0, 0.0, 50.0, tall); ui.p.pebble(s, x + 22.0, low, size, t); ui.p.restore();
    }

    fn pill(&mut self, ui: &mut Ui, v: usize, b: &[f32], playing: bool) {
        let w = match v { REST => 140.0, DROP => 262.0, _ => self.size(ui, v).0 }; let (l, r) = (CX - w / 2.0, CX + w / 2.0); let words = self.isle.words[v].clone(); let t = ui.t; let waiting = self.isle.hover_at.is_some();
        match v {
            REST => {
                if self.set.pebble { if waiting { self.face(ui, l + 14.0, "wake", None, &sprites::WAVE, 0, false, &icons::MOON, MIST, 30.0); } else { let (s, u, _) = self.act(ui, "rest", None, &sprites::SLEEP, 0); let size = ui.p.crisp(0.8); ui.p.pebble(s.little(), l + 33.0, 25.0, size, u); } } else { ui.p.icon(&icons::MOON, l + 22.0, 15.0, 14.0, MIST); }
                let c = sys::local(); ui.p.text(r - 13.0, 15.0, &c.clock(), TIME.right(), FOAM); ui.later(60.02 - c.s as f32 - c.ms as f32 / 1000.0);
            }
            MUSIC => {
                let pal = self.set.pebble; ui.p.text(l + 43.0, 19.0, &words, STRONG.max(if pal { 110.0 } else { 120.0 }), FOAM); let c = self.isle.accent; if pal { self.face(ui, r - 88.0, "pill", Some(&sprites::PHONES), &sprites::DANCE, 0, false, &icons::MUSIC_NOTES, c, 38.0); }
                for i in 0..4 { let v = if playing && self.motion == Motion::Full && self.set.react_to_sound { 4.0 + ((b[i * 7 + 1] + b[i * 7 + 3]) * 0.62).min(1.0) * 14.0 } else if playing { [9.0, 15.0, 11.0, 7.0][i] } else { 4.0 }; ui.p.round(r - 36.0 + i as f32 * 5.5, 19.0 - v / 2.0, 3.5, v, 1.75, c); }
            }
            TIMER => {
                let now = sys::now(); let Some(x) = self.timers.main(now) else { return }; let (level, v, on) = (x.level(now), x.value(now), x.running()); let watch = x.kind == Kind::Stopwatch;
                if !watch { ui.p.rect(CX - self.isle.w.x / 2.0, 35.5, self.isle.w.x * level, 3.0, GOLD); } self.face(ui, l + 10.0, "pill", Some(&sprites::WAVE), &sprites::IDLE, 8, false, &icons::TIMER, GOLD, 38.0); ui.p.text(l + 62.0, 18.5, &words, STRONG.max(w - 110.0), FOAM); let clocks = self.isle.clocks.clone(); ui.p.text(r - 16.0, 18.5, &clocks, TIME.right(), if on { FOAM } else { MIST });
                if on { ui.later(if watch { 1.0 - (v % 1000) as f32 / 1000.0 } else { (v % 1000) as f32 / 1000.0 } + 0.01); }
            }
            WAIT => { self.face(ui, l + 10.0, "ask", Some(&sprites::WAVE), &sprites::IDLE, 1, true, self.agents.waiting().map_or(&icons::TERMINAL_WINDOW, |a| panels::brand(a.agent)), FOAM, 38.0); ui.p.text(l + 62.0, 19.0, &words, STRONG.max(w - 90.0), FOAM); let pulse = if self.motion == Motion::Full { ui.later(1.0 / 30.0); ((t * 3.2).sin() * 0.5 + 0.5) as f32 } else { 0.0 }; ui.p.dot(r - 20.0, 19.0, 4.5 + pulse * 4.0, GARIBALDI.a(0.25 * pulse)); ui.p.dot(r - 20.0, 19.0, 4.5, GARIBALDI); }
            WORK => { self.face(ui, l + 10.0, "pill", None, &sprites::WORK, 0, false, self.agents.working().map_or(&icons::TERMINAL_WINDOW, |a| panels::brand(a.agent)), MIST, 38.0); ui.p.text(l + 62.0, 19.0, &words, STRONG.max(w - 110.0), FOAM); let clocks = self.isle.clocks.clone(); ui.p.text(r - 16.0, 19.0, &clocks, TIME.right(), MIST); ui.later(1.0); }
            NOTE => {
                let (pose, good, icon) = self.notice.as_ref().map_or((Pose::Wave, true, &icons::BELL), |n| (n.pose, n.good, n.icon)); let detail = self.isle.detail.clone(); let (tall, mid) = if detail.is_empty() { (38.0, 19.0) } else { (54.0, 27.0) }; let glad = pose != Pose::Idle; self.face(ui, l + 10.0, "note", glad.then_some(&sprites::WAVE), if glad { &sprites::GROOVE } else { &sprites::IDLE }, 0, pose == Pose::Celebrate, icon, GOLD, tall);
                if detail.is_empty() { ui.p.text(l + 62.0, mid, &words, STRONG.max(w - 102.0), FOAM); } else { ui.p.text(l + 62.0, mid - 9.0, &words, STRONG.max(w - 102.0), FOAM); ui.p.text(l + 62.0, mid + 10.0, &detail, DETAIL.max(w - 102.0), MIST); }
                // What it is about, or a way to put it aside while the pointer is here.
                let o = ui.spring(id("dismiss"), 0, (self.isle.view == NOTE && ui.over(l, 0.0, w, tall)) as u8 as f32, SETTLE); ui.p.save(); ui.p.fade(1.0 - o); ui.p.icon(if self.set.pebble { icon } else if good { &icons::CHECK } else { &icons::WARNING }, r - 22.0, mid, 17.0, if good { GOLD } else { CORAL }); ui.p.restore(); ui.p.save(); ui.p.fade(o); ui.p.icon(&icons::X, r - 22.0, mid, 12.0, FOAM); ui.p.restore();
            }
            _ => { let got = self.isle.caught > t; let say = if got { "Got it" } else { "Drop it here" }; if self.set.pebble { let (s, u, age) = if got { self.act(ui, "got", None, &sprites::WAVE, 0) } else { self.act(ui, "drop", Some(&sprites::WAVE), &sprites::IDLE, 1) }; let up = if got && age < 0.5 && !ui.still { ui.animate(); (age as f32 * 6.28).sin().max(0.0) * 9.0 } else { 0.0 }; let size = ui.p.crisp(0.8); ui.p.save(); ui.p.clip(l, 0.0, 160.0, 64.0); ui.p.pebble(s, l + 68.0, 8.0 + 86.0 * size - up, size, u); ui.p.restore(); } else { ui.p.icon(&icons::TRAY_ARROW_DOWN, l + 80.0, 32.0, 24.0, GOLD); } ui.p.text(l + 114.0, 32.0, say, Style::new(Font::Bold, 15.0), FOAM); }
        }
    }

    /// Split: a second activity buds off the pill.
    fn satellite(&mut self, ui: &mut Ui, what: Option<Activity>, pw: f32, playing: bool) -> f32 {
        let k = self.isle.sat.x; let x = CX + pw / 2.0 - 19.0 + k * 46.0; let q = 19.0 * (0.6 + k * 0.4).min(1.0); ui.p.dot(x, 23.0, q, SLATE); let neck = 1.0 - k * 1.5; if neck > 0.0 { ui.p.rect(x - 26.0, 23.0 - 13.0 * neck, 26.0, 26.0 * neck, SLATE); }
        let Some(what) = what else { return x + q }; let tab = match what { Activity::Timer => TAB_TIME, Activity::Music => 0, _ => TAB_AGENTS }; ui.p.save(); ui.p.fade(clamp01(k * 2.0 - 0.8));
        match what {
            Activity::Timer => { let now = sys::now(); if let Some(t) = self.timers.main(now) { let l = t.level(now); ui.p.circle(x, 23.0, 10.0, 4.0, SLATE_3); ui.p.arc(x, 23.0, 10.0, l, 4.0, GOLD); ui.later(1.0); } }
            Activity::Music => { let a = self.isle.cover.clone().filter(|a| !a.wide()); let pic = a.and_then(|a| ui.p.pic(a.id, || Some(a.px.clone()))); self.isle.rec.draw(ui.p, pic.as_ref(), x, 23.0, 30.0); if playing && self.motion == Motion::Full { ui.later(1.0 / 30.0); } }
            _ => { let i = self.agents.waiting().or(self.agents.working()).map_or(&icons::TERMINAL_WINDOW, |a| panels::brand(a.agent)); ui.p.icon(i, x, 23.0, 17.0, FOAM); }
        } ui.p.restore();
        if ui.hit(id("satellite"), Role::Button, match tab { 0 => "Open music", TAB_TIME => "Open timers", _ => "Open agents" }, x - 19.0, 4.0, 38.0, 38.0).click { self.open(tab, ui.t); } x + q
    }

    fn hover_open(&mut self, t: f64, hover: bool, ui: &mut Ui) {
        let s = &mut self.isle; if hover && s.carry.is_none() { s.hover_at.get_or_insert(t); } else { s.hover_at = None; }
        if self.set.open_on_hover { if let Some(h) = s.hover_at { if t - h > 0.28 { s.hover_at = None; let b = self.best_tab(); self.open(b, t); self.isle.by_hover = true; } else { ui.later(0.06); } } }
        let s = &mut self.isle; if s.open && s.by_hover { if ui.i.mouse.is_some() || ui.i.down { s.away_at = None; if ui.i.pressed { s.by_hover = false; } } else { let a = *s.away_at.get_or_insert(t); if t - a > 0.7 { self.shut(true); } else { ui.later(0.1); } } } else { s.away_at = None; }
    }
    fn keys(&mut self, ui: &mut Ui) {
        if !self.isle.open { return; } if ui.i.key(Key::Escape) { if self.isle.new_agent { self.isle.new_agent = false; } else if self.isle.meters && self.isle.tab == TAB_AGENTS { self.isle.meters = false; } else { self.shut(true); } return; }
        for c in ui.i.text.clone().chars() { if let Some(n) = c.to_digit(10).filter(|n| (1..=self.isle.order.len() as u32 + 1).contains(n)) { let to = self.isle.order.get(n as usize - 1).copied().unwrap_or(TAB_NOTES); self.isle.turn(to); ui.animate(); } else if c == ' ' && self.isle.tab == 0 && ui.m.focus.is_none() { self.toggle_music(); } }
    }

    // ---------------------------------------------------------------- the record in its sleeve
    /// A new song: the record slides home, the cover changes, and the new record comes out.
    fn follow_song(&mut self, t: f64, dt: f32, ui: &mut Ui) {
        let song = self.song(); let art = self.player().and_then(|p| p.art.clone()); let playing = self.player().is_some_and(|p| p.playing); let s = &mut self.isle; let show = s.open && s.tab == 0 && !ui.still && s.rec.out.x > 0.1;
        if song != s.song && s.swap.is_none() { if show && !s.song.is_empty() && !song.is_empty() { s.swap = Some(t + 0.2); } else { s.song = song.clone(); s.song_at = t; } }
        if let Some(at) = s.swap { ui.animate(); if t >= at { s.swap = None; s.song = song.clone(); s.song_at = t; s.rec.angle = 0.0; } }
        // Covers often come a moment after the title. The old one stays until then, rather than blinking.
        if s.song == song && s.cover != art { if art.is_none() && !song.is_empty() && t - s.song_at < 1.5 { ui.later(0.3); } else { if let Some(o) = s.old.take() { ui.p.forget(o.id); ui.p.forget(key(("glow", o.id))); } let c = art.as_ref().and_then(|a| a.accent); s.accent = c.unwrap_or(GOLD); s.tint = c.unwrap_or(MINT); s.old = std::mem::replace(&mut s.cover, art); s.mixed = if ui.still { 1.0 } else { 0.0 }; } }
        if s.mixed < 1.0 { s.mixed = (s.mixed + dt / 0.35).min(1.0); ui.animate(); } else if let Some(o) = s.old.take() { if s.cover.as_ref().map(|c| c.id) != Some(o.id) { ui.p.forget(o.id); ui.p.forget(key(("glow", o.id))); } }
        if s.ds.x > 0.5 || s.sat.x > 0.5 { if self.motion == Motion::Full { s.rec.step(dt, playing); } else { let to = s.rec.out.to; s.rec.out.jump(to); s.rec.rate.jump(0.0); } } else { s.rec.rate.jump(playing as u8 as f32); s.rec.out.jump(0.0); s.swap = None; }
        for v in &mut s.vz { if ui.still { let to = v.to; v.jump(to); } }
    }
    fn sleeve(&mut self, ui: &mut Ui, b: &[f32], o: f32) {
        let s = &self.isle; let (w, h) = (s.ds.x, s.dh.x); if w <= 1.0 || h <= 1.0 { return; } let (x, y, r) = (CX + s.dx.x, s.dy.x, s.dr.x.max(1.0)); let (a, old, mixed) = (s.cover.clone(), s.old.clone().filter(|_| s.mixed < 1.0), s.mixed); let of = |ui: &mut Ui, a: &Option<Arc<Art>>| a.as_ref().and_then(|a| ui.p.pic(a.id, || Some(a.px.clone()))); let (pic, was) = (of(ui, &a), of(ui, &old));
        let out = s.rec.out.x; if out > 0.004 && w > 60.0 { let rx = x + w * record::SLIDE * out; if s.vz[0].x > 0.01 && s.tab == 0 { record::ring(ui.p, rx, y, w / 2.0, &b[..36], s.accent, o * clamp01(s.vz[0].x) * clamp01(out)); } // Only the part beside the sleeve is drawn. The rest could not be seen.
            let edge = x + w / 2.0 - r; ui.p.save(); ui.p.clip(edge, y - w, w * 2.0, w * 2.0); self.isle.rec.pressed(ui.p, if mixed < 0.5 && was.is_some() { was.as_ref() } else { pic.as_ref() }, rx, y, w - 4.0, Some(self.isle.accent)); ui.p.restore(); }
        let (l, t) = (x - w / 2.0, y - h / 2.0); if w > 60.0 { for i in 0..4 { let g = 3.0 + i as f32 * 3.0; ui.p.round(l - g / 2.0, t + 2.0, w + g, h + g, r + g / 2.0, Colour::hex(0).a(0.07 * o)); } }
        let bare = |ui: &mut Ui| { ui.p.round(l, t, w, h, r, FOREST_2); ui.p.icon(&icons::MUSIC_NOTES, x, y, h * 0.42, GOLD); }; match (&was, old.is_some()) { (Some(p), _) => ui.p.cover(p, l, t, w, h, r, 0.5), (None, true) => bare(ui), _ => {} }
        ui.p.save(); if old.is_some() { ui.p.fade(mixed); } match &pic { Some(p) => ui.p.cover(p, l, t, w, h, r, 0.5), None => bare(ui) } ui.p.restore(); ui.p.round_line(l + 0.5, t + 0.5, w - 1.0, h - 1.0, (r - 0.5).max(0.5), 1.0, FOAM.a(0.16));
        // The arm rests on the groove the song has reached, and lifts off when it stops.
        let on = clamp01((out - 0.75) * 4.0) * clamp01((w - 110.0) / 30.0) * self.isle.tabs[0]; if on > 0.01 { let now = sys::now(); let (playing, f) = self.player().map_or((false, 0.0), |p| (p.playing, if p.len > 0 { (self.isle.scrub.map_or(p.now(now), |s| s.0) as f32 / p.len as f32).clamp(0.0, 1.0) } else { 0.4 })); let held = self.isle.rec.held; let to = if playing || held { 0.90 - 0.44 * f } else { 1.18 }; let s = &mut self.isle; if (s.arm.to - to).abs() > 0.002 { s.arm.aim(to); } let half = w / 2.0 - 2.0; ui.p.save(); ui.p.fade(on); record::arm(ui.p, x + w * record::SLIDE * out, y, half, s.arm.x * half, clamp01((s.arm.x - 0.9) * 4.0), s.accent); ui.p.restore(); }
        // In the pill, whose music it is.
        if w < 60.0 && w > 14.0 { if let Some(p) = self.player().cloned() { let (bx, by) = (l + w - 1.5, t + h - 2.0); let k = clamp01((60.0 - w) / 20.0); ui.p.save(); ui.p.fade(k); ui.p.dot(bx, by, 8.5, SLATE); self.logo(ui, &p, bx, by, 13.0, FOAM); ui.p.restore(); } }
    }
    /// The icon of the program a song comes from, as Windows shows it, or a drawn one until that is known.
    pub fn logo(&self, ui: &mut Ui, p: &crate::media::Player, x: f32, y: f32, size: f32, c: Colour) { self.logo_of(ui, &p.app, p.icon(), x, y, size, c) }
    pub fn logo_of(&self, ui: &mut Ui, app: &str, or: &'static Icon, x: f32, y: f32, size: f32, c: Colour) {
        if let Some(Some((n, px))) = self.logos.get(app) { if let Some(pic) = ui.p.pic(key(("logo", *n)), || Some(px.clone())) { ui.p.image(&pic, (0.0, 0.0, pic.w, pic.h), (x - size / 2.0, y - size / 2.0, size, size), false); return; } } ui.p.icon(or, x, y, size, c);
    }
    pub fn cover_pic(&self, ui: &mut Ui) -> Option<kelp_ui::gfx::Pic> { let a = self.isle.cover.clone()?; ui.p.pic(a.id, || Some(a.px.clone())) }

    // ---------------------------------------------------------------- behind the open panel
    fn open_back(&mut self, ui: &mut Ui, b: &[f32], h: f32, o: f32, _playing: bool) {
        let t = ui.t; let a = self.isle.tabs[0] * o; let has = !self.players.is_empty();
        let (theme, own) = self.scene(); let tag = own.as_ref().map_or(key(theme as u8), Stage::tag);
        if !self.isle.open && a < 0.01 || !has || theme == Theme::Cover { if self.isle.stage.take().is_some() { ui.p.forget(key("stage")); } } else if a > 0.01 && self.isle.stage.as_ref().is_none_or(|s| s.tag != tag) {
            // Their own pictures are read and prepared by another thread. The scene before stays until then.
            if let Some(o) = own { if self.isle.scene_wait != tag && self.isle.scene_bad != tag { self.isle.scene_wait = tag; let bus = self.bus.clone(); let make = move || kelp_ui::gfx::decode_file(&sys::home().join("scenes").join(&o.file).to_string_lossy(), 2400).and_then(|p| Stage::own(&p, &o)).map(Box::new); if self.demo { let s = make(); self.hang(tag, s); } else { let _ = std::thread::Builder::new().name("scene".into()).spawn(move || { unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED); } bus.send(Event::Scene(tag, make())); }); } } }
            else { let s = Stage::new(theme).map(Box::new); self.hang(tag, s); }
        }
        if a > 0.01 && has && self.isle.stage.is_some() {
            ui.p.save(); ui.p.translate(CX - 340.0, h - OPEN_H); ui.p.fade(a); let calm = ui.still || self.motion != Motion::Full; let s = &mut self.isle; if let Some(g) = &mut s.stage { s.grain = g.draw(ui.p, 680.0, OPEN_H, &b[..32], t, calm); /* The icons of the bar need something dark behind them. */ if g.theme == Theme::Own { for i in 0..26 { ui.p.rect(0.0, i as f32 * 2.4, 680.0, 2.4, SLATE.a(0.72 * (1.0 - i as f32 / 26.0))); } } } let k2 = clamp01(s.vz[2].x); if k2 > 0.01 { s.forest.draw(ui.p, 680.0, OPEN_H, &b[..32], t, ui.dt, (0.57, 0.2), k2); } ui.p.restore(); if !calm { ui.later(1.0 / 24.0); }
        } else if a > 0.01 && has {
            ui.p.save(); ui.p.translate(CX - 340.0, 0.0); let (new, old, m) = (self.isle.cover.clone(), self.isle.old.clone(), self.isle.mixed); for (art, k) in [(old, if m < 1.0 { 1.0 } else { 0.0 }), (new, m)] { if let Some(g) = art.filter(|_| k > 0.0).and_then(|a| ui.p.pic(key(("glow", a.id)), || Some(a.glow.clone()))) { ui.p.save(); ui.p.fade(a * k); ui.p.image(&g, (0.5, 0.0, 67.0, 23.5), (-16.0, 0.0, 712.0, OPEN_H + 8.0), false); ui.p.restore(); } }
            ui.p.translate(0.0, h - OPEN_H); let s = &mut self.isle; let (k1, k2) = (clamp01(s.vz[1].x), clamp01(s.vz[2].x)); if k1 > 0.01 { record::tide(ui.p, 680.0, OPEN_H, &b[..32], t, s.tint, a * k1); } if k2 > 0.01 { s.forest.draw(ui.p, 680.0, OPEN_H, &b[..32], t, ui.dt, (0.57, 0.2), a * k2); } ui.p.restore();
        }
        let a = self.isle.tabs[TAB_TIME] * o; if a > 0.01 { self.water(ui, h, a); }
    }
    /// The scene behind the music right now.
    pub fn scene(&self) -> (Theme, Option<OwnScene>) { let (t, f) = match &self.isle.tour { Some((t, f)) if self.set.scene_per_song => (*t, f.as_str()), _ => (self.set.theme, self.set.own_scene.as_str()) }; if t != Theme::Own { return (t, None); } match self.set.scenes.iter().find(|s| s.file == f) { Some(s) => (Theme::Own, Some(s.clone())), None => (Theme::Sunset, None) } }
    pub fn hang(&mut self, tag: u64, s: Option<Box<Stage>>) { self.isle.scene_wait = 0; match s { Some(s) => { self.isle.stage = Some(match &self.isle.stage { Some(old) => s.after(old), None => *s }); self.isle.grain = 0.8; } None => self.isle.scene_bad = tag } host::wake(crate::app::ISLAND); }
    /// All scenes there are, Kelp's and their own.
    pub fn scenes(&self) -> Vec<(Theme, String)> { Theme::ALL.into_iter().map(|t| (t, String::new())).chain(self.set.scenes.iter().map(|s| (Theme::Own, s.file.clone()))).collect() }
    /// A new song gets a scene it did not just have. The same song finds the same one when it can.
    pub fn next_scene(&mut self, song: &str) { let mut all = self.scenes(); all.remove(0); if all.is_empty() { return; } let now = self.isle.tour.clone(); let mut i = (key(song) % all.len() as u64) as usize; if Some(&all[i]) == now.as_ref() { i = (i + 1) % all.len(); } self.isle.tour = Some(all.swap_remove(i)); }
    /// The panel is a tank that drains as the timer runs. Touch it and it moves.
    fn water(&mut self, ui: &mut Ui, h: f32, a: f32) {
        let now = sys::now(); let (level, running) = self.timers.main(now).map_or((0.0, false), |x| (if x.kind == Kind::Stopwatch { 0.28 } else { x.level(now) }, x.running())); let s = &mut self.isle; let x0 = CX - 340.0; let n = s.sea.len();
        s.level.aim(if self.timers.list.is_empty() { 30.0 } else { 160.0 * level + 6.0 }); if ui.still { let to = s.level.to; s.level.jump(to); s.sea.fill(0.0); s.seav.fill(0.0); } else { s.level.step(ui.dt); }
        let base = h - s.level.x; let dt = ui.dt / 2.0; for _ in 0..2 { for i in 0..n { let (p, q) = (s.sea[i.saturating_sub(1)], s.sea[(i + 1).min(n - 1)]); s.seav[i] += ((p + q - 2.0 * s.sea[i]) * 420.0 - s.sea[i] * 18.0 - s.seav[i] * 2.2) * dt; } for i in 0..n { s.sea[i] += s.seav[i] * dt; } }
        let calm = self.motion != Motion::Full; let tt = if calm { 0.0 } else { (ui.t % 10_000.0) as f32 }; let y = |i: usize| base - s.sea[i].clamp(-26.0, 26.0) + (i as f32 * 0.16 + tt * 1.5).sin() * 1.8;
        let mut top = vec![(x0 - 30.0, y(0))]; top.extend((0..n).map(|i| (x0 + i as f32 * 8.0, y(i)))); top.push((x0 + 712.0, y(n - 1))); let mid = y(42); let mut all = top.clone(); all.push((x0 + 712.0, h + 2.0)); all.push((x0 - 30.0, h + 2.0)); ui.p.poly(&all, FOREST_2.a(a)); ui.p.stroke(&top, 3.0, GOLD.a(a));
        if self.set.pebble && s.fade[OPEN] > 0.02 {
            let glad = s.cheer - ui.t; let slope = ((s.sea[46] - s.sea[38]) * 0.02).clamp(-0.16, 0.16); let (pose, u, _) = self.act(ui, "raft", None, &sprites::FLOAT, 0); let size = ui.p.crisp(0.9); let hop = if glad > 0.0 && !ui.still { ui.animate(); (glad as f32 * 7.0).sin().abs() * 12.0 * (glad as f32).min(1.0) } else { 0.0 }; let low = mid.min(h - 8.0) + 11.0 - hop;
            ui.p.save(); ui.p.fade(a * self.isle.fade[OPEN]); ui.p.translate(x0 + 350.0, low); ui.p.rotate(slope); ui.p.pebble(pose, 0.0, 0.0, size, u); ui.p.restore();
            let live = ui.live; ui.live = self.isle.open && self.isle.tab == TAB_TIME; let top = (low - 62.0).max(48.0); if low - top > 8.0 && ui.hit(key("raft"), Role::Button, "Pebble", x0 + 292.0, top, 116.0, low - top).pressed { self.isle.splash(310.0, 220.0); self.isle.bubbles(340.0, 8); } ui.live = live;
        }
        let moving = self.isle.seav.iter().any(|v| v.abs() > 0.4); if !ui.still && (moving || !self.isle.level.still() && (self.isle.level.x - self.isle.level.to).abs() > 0.3) { ui.animate(); } else if !calm && running { ui.later(1.0 / 60.0); } else if !calm { ui.later(1.0 / 30.0); }
    }
    fn float_bubbles(&mut self, ui: &mut Ui, _h: f32, dt: f32) { if self.isle.bub.is_empty() { return; } if ui.still { self.isle.bub.clear(); return; } ui.animate(); for b in &mut self.isle.bub { b.y -= b.v * dt; b.p += dt * 4.0; ui.p.circle(CX - 340.0 + b.x + b.p.sin() * 4.0, b.y, b.r, 1.3, FOG.a(clamp01(b.y / 70.0))); } self.isle.bub.retain(|b| b.y > 4.0); }
    pub fn skip(&mut self, d: f32) { if let Some(p) = self.player() { let a = p.app.clone(); self.isle.dir = d; self.media.send(if d > 0.0 { Do::Next(a) } else { Do::Prev(a) }); } }
}
