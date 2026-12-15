//! The island: its sizes, how it moves between them, and what each one shows.
use crate::{app::Kelp, media::{Art, Do}, panels, sys};
use kelp_core::{activity::Activity, clock, settings::Motion, spring::{clamp01, Feel, Spring, DRIFT, SETTLE, SURFACE}, timers::Kind};
use kelp_ui::{gfx::key, host::defer, icons::{self, Icon}, record::{self, Forest, Record}, sprites::{self, Sheet}, theme::*, ui::{id, Role, STRONG}, Font, Key, Style, Ui};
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
pub const TIME: Style = Style::new(Font::Time, 12.0);

const REST: usize = 0; const MUSIC: usize = 1; const TIMER: usize = 2; const WAIT: usize = 3; const WORK: usize = 4; const NOTE: usize = 5; const DROP: usize = 6; const OPEN: usize = 7;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose { Idle, Celebrate, Wave }
impl Pose { fn sheet(self) -> &'static Sheet { match self { Pose::Idle => &sprites::IDLE, Pose::Celebrate => &sprites::CELEBRATE, Pose::Wave => &sprites::WAVE } } }

pub struct Bubble { x: f32, y: f32, r: f32, v: f32, p: f32 }
pub struct Isle {
    pub open: bool, pub by_hover: bool, pub by_key: bool, pub tab: usize, pub opened_at: f64, pub asked_at: f64, pub answered: Option<(bool, f64)>, pub caught: f64, pub open_after_catch: bool, cheer: f64,
    view: usize, fade: [f32; 8], w: Spring, h: Spring, r: Spring, pub openk: Spring, sat: Spring, hover_at: Option<f64>, away_at: Option<f64>,
    pub viz: usize, vz: [Spring; 3], pub rec: Record, dx: Spring, dy: Spring, ds: Spring, arm: Spring, forest: Forest, song: String, swap: Option<f64>, pub dir: f32, cover: Option<Arc<Art>>, pub accent: Colour, pub scrub: Option<(i64, f64)>, pub grab: Option<f32>, pub line: Spring,
    tabs: [f32; 5], tabx: [Spring; 5], sea: Vec<f32>, seav: Vec<f32>, level: Spring, bub: Vec<Bubble>, seed: u32,
    words: [String; 8], clocks: String,
    pub filter: usize, pub find: String, pub scroll: Spring, pub copied: Option<(u64, f64)>, pub said: Option<(String, f64)>, pub typing: String, pub typo: bool, pub todo: String, pub todo_at: usize,
    pub agent: Option<String>, pub new_agent: bool, pub which: usize, pub folder: String, pub task: String, pub trouble: String, pub reply: String, pub windows: HashMap<String, (isize, Vec<u32>)>, pub read_at: Spring, pub list_at: usize, pub muted: Option<bool>,
}
impl Isle {
    pub fn new(viz: kelp_core::settings::Viz) -> Isle {
        let s = |x, f| Spring::new(x, f); let viz = viz as usize; let mut vz = [s(0.0, SETTLE); 3]; vz[viz].jump(1.0); let mut fade = [0.0; 8]; fade[REST] = 1.0;
        Isle { open: false, by_hover: false, by_key: false, tab: TAB_HOME, opened_at: -9.0, asked_at: -9.0, answered: None, caught: -9.0, open_after_catch: false, cheer: -9.0, view: REST, fade, w: s(60.0, SURFACE), h: s(0.0, SURFACE), r: s(15.0, SURFACE), openk: s(0.0, SETTLE), sat: s(0.0, SETTLE), hover_at: None, away_at: None,
            viz, vz, rec: Record::default(), dx: s(-74.0, SURFACE), dy: s(19.0, SURFACE), ds: s(0.0, SURFACE), arm: s(0.0, SETTLE), forest: Forest::default(), song: String::new(), swap: None, dir: 1.0, cover: None, accent: GOLD, scrub: None, grab: None, line: s(0.0, SURFACE),
            tabs: [0.0; 5], tabx: [s(0.0, Feel { k: 300.0, z: 0.74 }); 5], sea: vec![0.0; 86], seav: vec![0.0; 86], level: s(0.0, DRIFT), bub: vec![], seed: 7, words: Default::default(), clocks: String::new(),
            filter: 0, find: String::new(), scroll: s(0.0, SETTLE), copied: None, said: None, typing: String::new(), typo: false, todo: String::new(), todo_at: 0, agent: None, new_agent: false, which: 0, folder: std::env::var("KELP_TEST_FOLDER").unwrap_or_default(), task: String::new(), trouble: String::new(), reply: String::new(), windows: HashMap::new(), read_at: s(0.0, SETTLE), list_at: 0, muted: None }
    }
    pub fn show(&mut self, tab: usize, t: f64) { if !self.open { self.open = true; self.opened_at = t; self.tabs = [0.0; 5]; self.tabs[tab] = 1.0; for x in &mut self.tabx { x.jump(0.0); } self.tab = tab; self.by_key = false; self.agent = None; self.new_agent = false; self.read_at.jump(0.0); } else { self.turn(tab); } }
    pub fn turn(&mut self, tab: usize) { if tab == self.tab { return; } let d = if tab > self.tab { 1.0 } else { -1.0 }; self.tabx[self.tab].aim(-18.0 * d); self.tabx[tab].jump(26.0 * d).aim(0.0); self.tab = tab; self.answered = None; }
    pub fn splash(&mut self, x: f32, f: f32) { for i in -5i32..=5 { let k = (x / 8.0).round() as i32 + i; if (0..86).contains(&k) { self.seav[k as usize] += f * (1.0 - i.abs() as f32 / 6.0); } } }
    fn rnd(&mut self) -> f32 { self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345); ((self.seed >> 8) & 0xFFFF) as f32 / 65_536.0 }
    pub fn bubbles(&mut self, x: f32, n: usize) { for _ in 0..n { let b = Bubble { x: x + (self.rnd() - 0.5) * 110.0, y: 220.0 + self.rnd() * 24.0, r: 1.5 + self.rnd() * 4.0, v: 45.0 + self.rnd() * 80.0, p: self.rnd() * 6.0 }; self.bub.push(b); } }
    pub fn cheer(&mut self, t: f64) { self.cheer = t + 3.2; if self.open { self.bubbles(330.0, 26); self.splash(310.0, 260.0); } }
    pub fn tabs_at(&self, i: usize) -> (f32, f32) { (self.tabs[i], self.tabx[i].x) }
    /// Looks once, because it searches the whole path.
    pub fn has(&self, a: kelp_core::agents::Agent) -> bool { thread_local!(static HAVE: [bool; 4] = kelp_core::agents::Agent::ALL.map(crate::acp::installed)); HAVE.with(|h| h[kelp_core::agents::Agent::ALL.iter().position(|x| *x == a).unwrap_or(0)]) }
    pub fn cheering(&self, t: f64) -> bool { self.cheer > t }
}

impl Kelp {
    pub fn island(&mut self, ui: &mut Ui) -> (f32, f32, f32, f32) {
        let (t, dt) = (ui.t, ui.dt); if self.isle.open_after_catch && t >= self.isle.caught { self.isle.open_after_catch = false; self.isle.filter = 0; self.isle.find.clear(); self.isle.scroll.jump(0.0); self.open(TAB_POUCH, t); }
        let (act, second) = self.activity(t); let view = if self.isle.open { OPEN } else { match act { Activity::TimerDone | Activity::Notice => NOTE, Activity::AgentWaiting => WAIT, Activity::Drop => DROP, Activity::Timer => TIMER, Activity::Music => MUSIC, Activity::AgentWorking => WORK, Activity::Rest => REST } };
        let (w, h, r) = self.size(ui, view); let still = ui.still; let full = self.motion == Motion::Full; let s = &mut self.isle;
        if view != s.view || w != s.w.to || h != s.h.to { let f = if w >= s.w.to { SURFACE } else { SETTLE }; s.w.aim_with(w, f); s.h.aim_with(h, f); s.r.aim_with(r, f); s.openk.aim_with((view == OPEN) as u8 as f32, if view == OPEN { SURFACE } else { SETTLE }); s.view = view; }
        // The record in the pill and the record in the panel are the same object. It travels.
        let has = !self.players.is_empty(); let s = &mut self.isle; let (big, small) = (view == OPEN && s.tab == 0 && has, view == MUSIC); let f = if big { SURFACE } else { SETTLE };
        if big { s.dx.aim_with(-222.0, f); s.dy.aim_with(136.0, f); s.ds.aim_with(136.0, f); } else if small { s.dx.aim_with(-w / 2.0 + 24.0, f); s.dy.aim_with(19.0, f); s.ds.aim_with(27.0, f); } else { s.ds.aim_with(0.0, f); } s.arm.aim(big as u8 as f32);
        for (i, v) in s.vz.iter_mut().enumerate() { v.aim((i == s.viz) as u8 as f32); }
        let has_sat = second.is_some() && view != OPEN; s.sat.aim_with(has_sat as u8 as f32, if has_sat { SURFACE } else { SETTLE });
        for x in [&mut s.w, &mut s.h, &mut s.r, &mut s.openk, &mut s.sat, &mut s.dx, &mut s.dy, &mut s.ds, &mut s.arm, &mut s.line, &mut s.scroll, &mut s.read_at].into_iter().chain(&mut s.vz).chain(&mut s.tabx) { if still { let to = x.to; x.jump(to); } else { x.step(dt); if !x.still() { ui.animate(); } } }
        // Old contents leave quickly, new ones wait a beat and arrive.
        let busy = s.fade.iter().enumerate().any(|(i, f)| i != view && *f > 0.35);
        for (i, f) in s.fade.iter_mut().enumerate() { let to = (i == view) as u8 as f32; if *f != to { *f = if still { to } else if i == view { if busy { *f } else { (*f + dt / 0.17).min(1.0) } } else { (*f - dt / 0.09).max(0.0) }; ui.animate(); } }
        let busy = s.tabs.iter().enumerate().any(|(i, f)| i != s.tab && *f > 0.3); for (i, f) in s.tabs.iter_mut().enumerate() { let to = (i == s.tab) as u8 as f32; if *f != to { *f = if still { to } else if i == s.tab { if busy { *f } else { (*f + dt / 0.2).min(1.0) } } else { (*f - dt / 0.11).max(0.0) }; ui.animate(); } }

        self.follow_song(t, dt, ui); let s = &self.isle;
        // Touching the closed island.
        let (pw, ph) = (s.w.x, s.h.x); let mut hover = false; let mut press = 0.0;
        if view != OPEN && s.fade[OPEN] < 0.5 {
            let name = self.isle.words[view].clone(); let label = if name.is_empty() { "Open Kelp".to_string() } else { format!("Kelp: {name}") }; let hit = ui.hit(id("pill"), Role::Button, &label, CX - pw / 2.0, 0.0, pw, ph + 2.0); hover = hit.hover; press = ui.spring(id("pill"), 0, hit.down as u8 as f32, kelp_core::spring::NUDGE);
            if hit.click { let b = if let Some(n) = &self.notice { n.tab } else { self.best_tab() }; self.open(b, t); }
            if hit.right { if let Some(h) = kelp_ui::host::hwnd(crate::app::ISLAND) { defer(move || unsafe { let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(Some(h), sys::TRAY, Default::default(), windows::Win32::Foundation::LPARAM(0x0205)); }); } }
        }
        self.hover_open(t, hover, ui); let swell = ui.spring(id("pill"), 1, (hover && view != DROP) as u8 as f32, SURFACE) * 8.0;
        let s = &self.isle; let (pw, ph, pr) = ((s.w.x + swell - press * 10.0).max(0.0), (s.h.x + swell * 0.3 - press * 1.5).max(0.0), s.r.x); let o = clamp01(s.openk.x);

        // ---- drawing
        let playing = self.player().is_some_and(|p| p.playing); let see = (view == MUSIC && full) || (view == OPEN && s.tab == 0); let b = self.bands(dt, see && playing && !self.full); let heard = b.iter().any(|v| *v > 0.0);
        if self.catch && view != OPEN { ui.p.rect(CX - 300.0, 0.0, 600.0, 84.0, Colour::hex(0).a(1.0 / 255.0)); }
        let mut right = CX + pw / 2.0; if self.isle.sat.x > 0.01 { right = self.satellite(ui, second, pw, playing); }
        let Some(shape) = ui.p.island(CX, pw, ph, pr) else { return (0.0, 0.0, 1.0, 1.0) }; ui.p.fill(&shape, SLATE); ui.p.save(); ui.p.clip_shape(&shape);
        if o > 0.01 { self.open_back(ui, &b, ph, o, playing); }
        for v in [REST, MUSIC, TIMER, WAIT, WORK, NOTE, DROP] { let a = self.isle.fade[v]; if a > 0.01 { ui.p.save(); ui.p.fade(a); ui.p.zoom_at(CX, 19.0, 0.96 + 0.04 * a); self.pill(ui, v, &b, playing); ui.p.restore(); } }
        self.record(ui, &b, o, playing); self.float_bubbles(ui, ph, dt);
        if o > 0.01 { let a = self.isle.fade[OPEN]; let live = ui.live; ui.live = view == OPEN && a > 0.5; ui.p.save(); ui.p.translate(CX - 340.0, 0.0); ui.p.fade(a); if a > 0.01 { panels::open(self, ui, &b); } ui.p.restore(); ui.live = live; }
        ui.p.restore();

        // ---- when to draw again
        if see && full && (playing || heard) { // Steady motion needs no more than about 60 frames. Openings, drags and scratches still get every one.
            if view == OPEN { ui.later(sys::beat()); } else { ui.later(1.0 / 30.0); } } if self.isle.rec.moving() && !still { ui.animate(); }
        if self.music_until > t { ui.later((self.music_until - t) as f32 + 0.02); } if let Some(n) = &self.notice { ui.later((n.until - t).max(0.02) as f32); } if self.isle.caught > t { ui.later((self.isle.caught - t) as f32 + 0.01); }
        self.keys(ui);
        if self.catch && view != OPEN { return (CX - 300.0, 0.0, 600.0, 84f32.max(ph + 1.0)); } let l = CX - pw / 2.0 - 15.0; (l, 0.0, (right + 15.0 - l).max(1.0), (if self.isle.sat.x > 0.01 { ph.max(46.0) } else { ph } + 1.0).max(1.0))
    }

    fn size(&mut self, ui: &mut Ui, v: usize) -> (f32, f32, f32) {
        let now = sys::now(); let s = &mut self.isle;
        let fit = |ui: &mut Ui, words: &str, extra: f32, least: f32| ((ui.p.width(words, STRONG) + extra).clamp(least, 340.0) / 2.0).ceil() * 2.0;
        match v {
            REST => (132.0, 30.0, 15.0), OPEN => (680.0, OPEN_H, 32.0), DROP => (262.0, 64.0, 26.0),
            MUSIC => { if let Some(p) = self.players.iter().find(|p| p.playing).or(self.players.first()) { s.words[MUSIC] = p.title.clone(); } (196.0, 38.0, 19.0) }
            TIMER => { if let Some(x) = self.timers.main(now) { s.words[TIMER] = x.name.clone(); s.clocks = clock(x.value(now) + if x.kind == Kind::Stopwatch { 0 } else { 999 }); } let c = ui.p.width(&s.clocks, TIME); (fit(ui, &s.words[TIMER], 94.0 + c, 160.0), 38.0, 19.0) }
            WAIT => { if let Some(a) = self.agents.waiting() { s.words[WAIT] = format!("{} needs an answer", a.agent.short()); } (fit(ui, &s.words[WAIT], 99.0, 200.0), 38.0, 19.0) }
            WORK => { if let Some(a) = self.agents.working() { s.words[WORK] = a.agent.short().into(); s.clocks = clock(now - a.since); } let c = ui.p.width(&s.clocks, TIME); (fit(ui, &s.words[WORK], 94.0 + c, 160.0), 38.0, 19.0) }
            _ => { if let Some(n) = &self.notice { s.words[NOTE] = n.text.clone(); } (fit(ui, &s.words[NOTE], 106.0, 160.0), 38.0, 19.0) }
        }
    }

    /// Pebble's head and shoulders in a pill, or an icon for people who keep Pebble away.
    fn face(&self, ui: &mut Ui, x: f32, s: &'static Sheet, i: &'static Icon, c: Colour, tall: f32) {
        if self.set.pebble { ui.p.save(); ui.p.clip(x, tall - 34.0, 44.0, 34.0); let t = self.pace(ui, s); ui.p.pebble(s, x + 21.0, tall - 34.0 + s.h as f32 + if s.name == "celebrate" { -11.0 } else { 1.0 }, 1.0, t); ui.p.restore(); } else { ui.p.icon(i, x + 21.0, tall / 2.0, 18.0, c); }
    }
    /// Animation time for a sprite, and the wake-up for its next frame. Light and Still hold the first frame.
    pub fn pace(&self, ui: &mut Ui, s: &Sheet) -> f64 { if self.motion != Motion::Full && !self.isle.open || ui.still { return 0.0; } let f = s.fps as f64; ui.later(((1.0 - (ui.t * f).fract()) / f) as f32 + 0.002); ui.t }

    fn pill(&mut self, ui: &mut Ui, v: usize, b: &[f32], playing: bool) {
        let w = match v { REST => 132.0, MUSIC => 196.0, DROP => 262.0, _ => self.size(ui, v).0 }; let (l, r) = (CX - w / 2.0, CX + w / 2.0); let words = self.isle.words[v].clone(); let t = ui.t; let waiting = self.isle.hover_at.is_some();
        match v {
            REST => {
                if self.set.pebble { let time = self.pace(ui, &sprites::SLEEP); ui.p.pebble(if waiting { &sprites::WAVE } else { &sprites::SLEEP }, l + 36.0, if waiting { 49.0 } else { 30.0 }, 1.0, time); } else { ui.p.icon(&icons::MOON, l + 22.0, 15.0, 14.0, MIST); }
                let c = sys::local(); ui.p.text(r - 13.0, 15.0, &c.clock(), TIME.right(), FOAM); ui.later(60.02 - c.s as f32 - c.ms as f32 / 1000.0);
            }
            MUSIC => {
                ui.p.text(l + 44.0, 19.0, &words, STRONG.max(98.0), FOAM); let c = self.isle.accent;
                for i in 0..6 { let v = if playing && self.motion == Motion::Full && self.set.react_to_sound { 3.0 + ((b[i * 5 + 1] + b[i * 5 + 2]) * 0.62).min(1.0) * 14.0 } else if playing { [7.0, 12.0, 9.0, 14.0, 8.0, 5.0][i] } else { 3.0 }; ui.p.round(r - 44.0 + i as f32 * 5.0, 19.0 - v / 2.0, 3.0, v, 1.5, c); }
            }
            TIMER => {
                let now = sys::now(); let Some(x) = self.timers.main(now) else { return }; let (level, v, on) = (x.level(now), x.value(now), x.running()); let watch = x.kind == Kind::Stopwatch;
                if !watch { ui.p.rect(CX - self.isle.w.x / 2.0, 35.5, self.isle.w.x * level, 3.0, GOLD); } self.face(ui, l + 10.0, &sprites::IDLE, &icons::TIMER, GOLD, 38.0); ui.p.text(l + 62.0, 18.5, &words, STRONG.max(w - 110.0), FOAM); let clocks = self.isle.clocks.clone(); ui.p.text(r - 16.0, 18.5, &clocks, TIME.right(), if on { FOAM } else { MIST });
                if on { ui.later(if watch { 1.0 - (v % 1000) as f32 / 1000.0 } else { (v % 1000) as f32 / 1000.0 } + 0.01); }
            }
            WAIT => { self.face(ui, l + 10.0, &sprites::WAITING, &icons::ROBOT, FOAM, 38.0); ui.p.text(l + 62.0, 19.0, &words, STRONG.max(w - 90.0), FOAM); let pulse = if self.motion == Motion::Full { ui.later(1.0 / 30.0); ((t * 3.2).sin() * 0.5 + 0.5) as f32 } else { 0.0 }; ui.p.dot(r - 20.0, 19.0, 4.5 + pulse * 4.0, GARIBALDI.a(0.25 * pulse)); ui.p.dot(r - 20.0, 19.0, 4.5, GARIBALDI); }
            WORK => { self.face(ui, l + 10.0, &sprites::WORKING, &icons::ROBOT, MIST, 38.0); ui.p.text(l + 62.0, 19.0, &words, STRONG.max(w - 110.0), FOAM); let clocks = self.isle.clocks.clone(); ui.p.text(r - 16.0, 19.0, &clocks, TIME.right(), MIST); ui.later(1.0); }
            NOTE => { let (pose, good) = self.notice.as_ref().map_or((Pose::Wave, true), |n| (n.pose, n.good)); self.face(ui, l + 10.0, pose.sheet(), if good { &icons::BELL } else { &icons::WARNING }, GOLD, 38.0); ui.p.text(l + 62.0, 19.0, &words, STRONG.max(w - 102.0), FOAM); if good { ui.p.icon(&icons::CHECK, r - 22.0, 19.0, 16.0, MINT); } else { ui.p.icon(&icons::WARNING, r - 22.0, 19.0, 16.0, CORAL); } }
            _ => { let got = self.isle.caught > t; let s = if got { &sprites::CATCH } else { &sprites::WAITING }; let say = if got { "Got it" } else { "Drop it here" }; if self.set.pebble { let time = self.pace(ui, s); ui.p.pebble(s, l + 80.0, 66.0, 1.0, time); } else { ui.p.icon(&icons::TRAY_ARROW_DOWN, l + 80.0, 32.0, 24.0, GOLD); } ui.p.text(l + 114.0, 32.0, say, Style::new(Font::Bold, 15.0), FOAM); }
        }
    }

    /// Split: a second activity buds off the pill.
    fn satellite(&mut self, ui: &mut Ui, what: Option<Activity>, pw: f32, playing: bool) -> f32 {
        let k = self.isle.sat.x; let x = CX + pw / 2.0 - 19.0 + k * 46.0; let q = 19.0 * (0.6 + k * 0.4).min(1.0); ui.p.dot(x, 23.0, q, SLATE); let neck = 1.0 - k * 1.5; if neck > 0.0 { ui.p.rect(x - 26.0, 23.0 - 13.0 * neck, 26.0, 26.0 * neck, SLATE); }
        let Some(what) = what else { return x + q }; let tab = match what { Activity::Timer => TAB_TIME, Activity::Music => 0, _ => TAB_AGENTS }; ui.p.save(); ui.p.fade(clamp01(k * 2.0 - 0.8));
        match what {
            Activity::Timer => { let now = sys::now(); if let Some(t) = self.timers.main(now) { let l = t.level(now); ui.p.circle(x, 23.0, 10.0, 4.0, SLATE_3); ui.p.arc(x, 23.0, 10.0, l, 4.0, GOLD); ui.later(1.0); } }
            Activity::Music => { let a = self.isle.cover.clone(); let pic = a.and_then(|a| ui.p.pic(a.id, || Some(a.px.clone()))); self.isle.rec.draw(ui.p, pic.as_ref(), x, 23.0, 27.0, 0.0, 0.0); if playing && self.motion == Motion::Full { ui.later(1.0 / 30.0); } }
            _ => { ui.p.icon(&icons::ROBOT, x, 23.0, 18.0, MIST); }
        } ui.p.restore();
        if ui.hit(id("satellite"), Role::Button, match tab { 0 => "Open music", TAB_TIME => "Open timers", _ => "Open agents" }, x - 19.0, 4.0, 38.0, 38.0).click { self.open(tab, ui.t); } x + q
    }

    fn hover_open(&mut self, t: f64, hover: bool, ui: &mut Ui) {
        let s = &mut self.isle; if hover { s.hover_at.get_or_insert(t); } else { s.hover_at = None; }
        if self.set.open_on_hover { if let Some(h) = s.hover_at { if t - h > 0.28 { s.hover_at = None; let b = self.best_tab(); self.open(b, t); self.isle.by_hover = true; } else { ui.later(0.06); } } }
        let s = &mut self.isle; if s.open && s.by_hover { if ui.i.mouse.is_some() || ui.i.down { s.away_at = None; if ui.i.pressed { s.by_hover = false; } } else { let a = *s.away_at.get_or_insert(t); if t - a > 0.7 { self.shut(true); } else { ui.later(0.1); } } } else { s.away_at = None; }
    }
    fn keys(&mut self, ui: &mut Ui) {
        if !self.isle.open { return; } if ui.i.key(Key::Escape) { if self.isle.new_agent { self.isle.new_agent = false; } else { self.shut(true); } return; }
        for c in ui.i.text.clone().chars() { if let Some(n) = c.to_digit(10).filter(|n| (1..=5).contains(n)) { self.isle.turn(n as usize - 1); ui.animate(); } else if c == ' ' && self.isle.tab == 0 && ui.m.focus.is_none() { self.toggle_music(); } }
    }

    // ---------------------------------------------------------------- the record
    /// Changing songs lifts one record away and drops the next one in.
    fn follow_song(&mut self, t: f64, dt: f32, ui: &mut Ui) {
        let song = self.song(); let art = self.player().and_then(|p| p.art.clone()); let (playing, pos) = self.player().map_or((false, 0.0), |p| (p.playing, if p.len > 0 { p.now(sys::now()) as f32 / p.len as f32 } else { 0.0 })); let s = &mut self.isle; let show = s.open && s.tab == 0 && self.set.record && !ui.still;
        if song != s.song && s.swap.is_none() { if show && !s.song.is_empty() && !song.is_empty() { s.rec.swap.aim_with(s.dir * 260.0, SETTLE); s.swap = Some(t + 0.16); } else { s.song = song.clone(); s.cover = None; } }
        if let Some(at) = s.swap { ui.animate(); if t >= at { s.swap = None; s.song = song.clone(); s.cover = None; s.rec.angle = 0.0; s.rec.swap.jump(-s.dir * 260.0).aim_with(0.0, SURFACE); s.dir = 1.0; } }
        if s.song == song && s.cover != art { if let Some(old) = &s.cover { ui.p.forget(old.id); } s.accent = art.as_ref().and_then(|a| a.accent).unwrap_or(GOLD); s.cover = art; }
        s.rec.arm.aim(pos); if s.ds.x > 0.5 || s.sat.x > 0.5 { if self.motion == Motion::Full { s.rec.step(dt, playing); } else { s.rec.lift.jump(!playing as u8 as f32); s.rec.arm.jump(pos); let to = s.rec.swap.to; s.rec.swap.jump(to); s.rec.rate.jump(0.0); } } else { s.rec.rate.jump(playing as u8 as f32); s.rec.lift.jump(!playing as u8 as f32); s.rec.arm.jump(pos); s.rec.swap.jump(0.0); s.swap = None; }
        for v in &mut s.vz { if ui.still { let to = v.to; v.jump(to); } }
    }
    fn record(&mut self, ui: &mut Ui, b: &[f32], o: f32, playing: bool) {
        let s = &self.isle; let size = s.ds.x; if size <= 1.0 { return; } let in_now = if s.tab == 0 { o } else { 0.0 }; let (x, y) = (CX + s.dx.x, s.dy.x); let a = s.cover.clone(); let pic = a.and_then(|a| ui.p.pic(a.id, || Some(a.px.clone()))); let _ = playing;
        if !self.set.record { let y = y + s.rec.swap.x; match &pic { Some(p) => ui.p.cover(p, x - size / 2.0, y - size / 2.0, size, size, size * 0.16, 0.5), None => { ui.p.round(x - size / 2.0, y - size / 2.0, size, size, size * 0.16, FOREST_2); ui.p.icon(&icons::MUSIC_NOTES, x, y, size * 0.4, GOLD); } } return; }
        if in_now > 0.1 && s.vz[0].x > 0.01 && size > 60.0 { record::ring(ui.p, x, y, size / 2.0, &b[..36], s.accent, in_now * clamp01(s.vz[0].x)); }
        self.isle.rec.draw(ui.p, pic.as_ref(), x, y + s.rec.swap.x, size, s.arm.x, b[1]);
    }
    pub fn cover_pic(&self, ui: &mut Ui) -> Option<kelp_ui::gfx::Pic> { let a = self.isle.cover.clone()?; ui.p.pic(a.id, || Some(a.px.clone())) }

    // ---------------------------------------------------------------- behind the open panel
    fn open_back(&mut self, ui: &mut Ui, b: &[f32], h: f32, o: f32, _playing: bool) {
        let t = ui.t; let a = self.isle.tabs[0] * o; let has = !self.players.is_empty();
        if a > 0.01 && has { ui.p.save(); ui.p.translate(CX - 340.0, h - OPEN_H); let s = &mut self.isle; let (k1, k2) = (clamp01(s.vz[1].x), clamp01(s.vz[2].x)); if k1 > 0.01 { record::tide(ui.p, 680.0, OPEN_H, &b[..32], t, s.accent, a * k1); } if k2 > 0.01 { s.forest.draw(ui.p, 680.0, OPEN_H, &b[..32], t, ui.dt, s.accent, (360.0, 96.0), a * k2); } ui.p.restore(); }
        let a = self.isle.tabs[TAB_TIME] * o; if a > 0.01 { self.water(ui, h, a); }
    }
    /// The panel is a tank that drains as the timer runs. Touch it and it moves.
    fn water(&mut self, ui: &mut Ui, h: f32, a: f32) {
        let now = sys::now(); let (level, running) = self.timers.main(now).map_or((0.0, false), |x| (if x.kind == Kind::Stopwatch { 0.28 } else { x.level(now) }, x.running())); let s = &mut self.isle; let x0 = CX - 340.0; let n = s.sea.len();
        s.level.aim(if self.timers.list.is_empty() { 30.0 } else { 160.0 * level + 6.0 }); if ui.still { let to = s.level.to; s.level.jump(to); s.sea.fill(0.0); s.seav.fill(0.0); } else { s.level.step(ui.dt); }
        let base = h - s.level.x; let dt = ui.dt / 2.0; for _ in 0..2 { for i in 0..n { let (p, q) = (s.sea[i.saturating_sub(1)], s.sea[(i + 1).min(n - 1)]); s.seav[i] += ((p + q - 2.0 * s.sea[i]) * 420.0 - s.sea[i] * 18.0 - s.seav[i] * 2.2) * dt; } for i in 0..n { s.sea[i] += s.seav[i] * dt; } }
        let calm = self.motion != Motion::Full; let tt = if calm { 0.0 } else { (ui.t % 10_000.0) as f32 }; let y = |i: usize| base - s.sea[i].clamp(-26.0, 26.0) + (i as f32 * 0.16 + tt * 1.5).sin() * 1.8;
        let mut top = vec![(x0 - 30.0, y(0))]; top.extend((0..n).map(|i| (x0 + i as f32 * 8.0, y(i)))); top.push((x0 + 712.0, y(n - 1))); let mid = y(42); let mut all = top.clone(); all.push((x0 + 712.0, h + 2.0)); all.push((x0 - 30.0, h + 2.0)); ui.p.poly(&all, FOREST_2.a(a)); ui.p.stroke(&top, 3.0, GOLD.a(a));
        if self.set.pebble && s.fade[OPEN] > 0.02 {
            let pose = if s.cheer > ui.t { &sprites::CELEBRATE } else { &sprites::FLOAT }; let t = self.pace(ui, pose); let low = mid.min(h - 8.0) + if pose.name == "float" { 12.0 } else { 4.0 } + pose.h as f32 * 0.0; ui.p.save(); ui.p.fade(a * self.isle.fade[OPEN]); ui.p.pebble(pose, x0 + 350.0, low, 1.0, t); ui.p.restore();
            let live = ui.live; ui.live = self.isle.open && self.isle.tab == TAB_TIME; if ui.hit(key("raft"), Role::Button, "Pebble", x0 + 292.0, low - 62.0, 116.0, 62.0).pressed { self.isle.splash(310.0, 220.0); self.isle.bubbles(340.0, 8); } ui.live = live;
        }
        let moving = self.isle.seav.iter().any(|v| v.abs() > 0.4); if !ui.still && (moving || !self.isle.level.still() && (self.isle.level.x - self.isle.level.to).abs() > 0.3) { ui.animate(); } else if !calm && running { ui.later(1.0 / 60.0); } else if !calm { ui.later(1.0 / 30.0); }
    }
    fn float_bubbles(&mut self, ui: &mut Ui, _h: f32, dt: f32) { if self.isle.bub.is_empty() { return; } if ui.still { self.isle.bub.clear(); return; } ui.animate(); for b in &mut self.isle.bub { b.y -= b.v * dt; b.p += dt * 4.0; ui.p.circle(CX - 340.0 + b.x + b.p.sin() * 4.0, b.y, b.r, 1.3, FOG.a(clamp01(b.y / 70.0))); } self.isle.bub.retain(|b| b.y > 4.0); }
    pub fn skip(&mut self, d: f32) { if let Some(p) = self.player() { let a = p.app.clone(); self.isle.dir = d; self.media.send(if d > 0.0 { Do::Next(a) } else { Do::Prev(a) }); } }
}
