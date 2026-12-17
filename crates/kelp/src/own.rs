//! Widgets people add themselves: where they are kept, how they are drawn, and what a click on one does.
//! What a widget may say is in kelp_core::widget. Everything here only draws shapes and keeps small values.
use crate::{app::{with, Kelp}, bus::{Bus, Event}, island::{TAB_HOME, TAB_NOTES, TAB_OWN}, net, sys};
use kelp_core::{settings::{Motion, TABS}, spring::{clamp01, NUDGE, SETTLE}, widget::{Env, Is, Now, Widget, TALL, WIDE, V}};
use kelp_ui::{gfx::key, host::{self, defer}, icons::{self, Icon}, sprites::{self, Sheet}, theme::*, ui::{Role, BODY}, Font, Style, Ui};
use std::collections::HashMap;

/// So many fit beside Kelp's own tabs.
pub const MOST: usize = 8;
#[derive(Clone)]
pub struct Own { pub w: Widget, pub kept: HashMap<String, V>, pub got: HashMap<String, V>, /** What was asked for, when, and whether it has gone out. */ asked: HashMap<String, (String, f64, bool)> }
impl Own {
    pub fn new(w: Widget) -> Own { let kept = sys::read(&format!("widgets/{}.keep", w.id)).and_then(|b| serde_json::from_slice::<serde_json::Map<String, serde_json::Value>>(&b).ok()).map(|m| m.iter().map(|(k, v)| (k.clone(), V::from(v))).collect()).unwrap_or_default(); Own { w, kept, got: HashMap::new(), asked: HashMap::new() } }
    pub fn tab(&self) -> String { format!("w:{}", self.w.id) }
    fn save(&self) { let m: serde_json::Map<String, serde_json::Value> = self.kept.iter().map(|(k, v)| (k.clone(), v.json())).collect(); if let Ok(b) = serde_json::to_vec(&m) { if b.len() < 64 * 1024 { sys::write(&format!("widgets/{}.keep", self.w.id), &b); } } }
}
pub fn face(w: &Widget) -> &'static Icon { icons::by_name(&w.icon).unwrap_or(&icons::PUZZLE_PIECE) }
/// The library that comes with Kelp.
pub fn library() -> Vec<Widget> { serde_json::from_str::<Vec<serde_json::Value>>(include_str!("../../../widgets/index.json")).unwrap_or_default().iter().filter_map(|v| Widget::read(v).ok()).collect() }
pub fn clock(t: f64) -> Now { let l = sys::local(); Now { year: l.y as i32, month: l.mo as u32, day: l.d as u32, weekday: l.wd as u32, hour: l.h as u32, minute: l.m as u32, second: l.s as u32, epoch: sys::now() as f64 / 1000.0, t } }

/// What someone did to a widget.
pub enum Did { Set(Vec<(String, V)>), Open(String), Copy(String), Timer(String) }
fn colour(s: &str) -> Colour {
    if let Some(h) = s.strip_prefix('#') { if let (6, Ok(n)) = (h.len(), u32::from_str_radix(h, 16)) { return Colour::hex(n); } }
    match s.trim() { "foam" => FOAM, "mist" => MIST, "gold" => GOLD, "orange" => GARIBALDI, "mint" => MINT, "coral" => CORAL, "dark" => INK, "slate" => SLATE_2, "line" => SLATE_3, "clear" => FOAM.a(0.0), _ => FOAM }
}
fn sheet(m: &str) -> &'static Sheet { match m { "wave" => &sprites::WAVE, "sleep" => &sprites::SLEEP, "dance" => &sprites::DANCE, "groove" => &sprites::GROOVE, "work" => &sprites::WORK, "float" => &sprites::FLOAT, "swim" => &sprites::SWIM, "phones" => &sprites::PHONES, _ => &sprites::IDLE } }
const GRAIN: [f32; 4] = [0.15, 0.65, 0.4, 0.9];
/// A bar of square pixels. Its edge crumbles, and a light runs along the part that is full.
pub fn pixels(ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, cell: f32, value: f32, c: Colour, back: Colour, shine: Option<f64>) {
    let step = cell + (cell * 0.22).max(1.0); let (n, rows) = (((w + step - cell) / step).floor().max(1.0) as usize, ((h + step - cell) / step).floor().max(1.0) as usize); let full = clamp01(value) * n as f32; let light = shine.map(|t| (t * 0.45).fract() as f32 * (n as f32 * 1.6)); let r = (cell * 0.2).min(2.0);
    for i in 0..n { for j in 0..rows { let on = (i as f32 + GRAIN[(j * 3 + i * 2) % 4] * if rows > 1 { 1.0 } else { 0.1 }) < full - if rows > 1 { 0.0 } else { 0.4 }; let mut k = if on { c } else { back }; if let Some(l) = light.filter(|_| on) { let d = (i as f32 + j as f32 * 0.6 - l).abs(); if d < 3.0 { k = k.mix(FOAM, 0.55 * (1.0 - d / 3.0)); } } ui.p.round(x + i as f32 * step, y + j as f32 * step, cell, cell, r, k); } }
}

/// Draws a widget with its top left corner at 0, 0. Nothing can be clicked while `ui.live` is off.
pub fn draw(ui: &mut Ui, w: &Widget, vars: &HashMap<String, V>, now: Now, salt: u64, pebble: bool) -> Vec<Did> {
    let mut did = vec![]; let mut pose = false; ui.p.save(); ui.p.clip(-4.0, -4.0, WIDE + 8.0, TALL + 8.0);
    for (n, s) in w.show.iter().enumerate() {
        for i in 0..s.times(&Env { vars, now, i: 0.0 }) {
            let e = Env { vars, now, i: i as f64 }; if !s.shown(&e) { continue; } let f = |k: &str, or: f32| s.num(k, &e, or); let one = key((salt, n, i)); let (x, y) = (f("x", 0.0), f("y", 0.0)); let c = colour(&s.text("colour", &e, "foam")); let back = colour(&s.text("back", &e, "line")); let (r, size) = (f("r", 8.0).clamp(0.0, 400.0), f("size", if s.is == Is::Pebble { 1.0 } else { 14.0 }));
            let style = || { let f = match s.text("font", &e, "text").as_str() { "bold" => Font::Bold, "sign" => Font::Sign, "time" => Font::Time, _ => Font::Text }; let t = Style::new(f, size.clamp(6.0, 120.0)); let t = if f == Font::Time && size > 24.0 { t.track(-0.05) } else { t }; match s.text("align", &e, "left").as_str() { "right" => t.right(), "centre" | "center" => t.centre(), _ => t } }; let most = f("w", 0.0);
            let words = if s.is == Is::Text { kelp_core::short(&s.text("text", &e, ""), 200) } else { String::new() }; let size = if s.is == Is::Pebble { size.clamp(0.4, 1.8) } else { size.clamp(2.0, 200.0) };
            // Where it is, for the pointer.
            let place = match s.is { Is::Box => (x, y, f("w", 0.0), f("h", 0.0)), Is::Bar => (x, y, f("w", 0.0), f("h", 10.0)), Is::Dot | Is::Ring => (x - r, y - r, r * 2.0, r * 2.0), Is::Icon => (x - size / 2.0, y - size / 2.0, size, size), Is::Pebble => (x - 40.0 * size, y - 86.0 * size, 80.0 * size, 86.0 * size), Is::Pixels => { let k = f("cell", 6.0); (x, y, s.rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as f32 * k, s.rows.len() as f32 * k) }
                Is::Text if s.tap.is_some() => { let w = ui.p.width(&words, style()); let l = match s.text("align", &e, "left").as_str() { "right" => x - w, "centre" | "center" => x - w / 2.0, _ => x }; (l - 4.0, y - size * 0.8, w + 8.0, size * 1.6) } _ => (x, y, 0.0, 0.0) };
            let (mut over, mut push) = (0.0, 1.0); let mut hit = None;
            if let Some(t) = &s.tap {
                let label = s.text("say", &e, ""); let h = ui.hit(one, Role::Button, if !label.is_empty() { &label } else if !words.is_empty() { &words } else { &w.name }, place.0, place.1, place.2, place.3); over = ui.spring(one, 0, h.hover as u8 as f32, SETTLE); push = ui.spring(one, 1, if h.down { 0.94 } else { 1.0 }, NUDGE); hit = Some(h);
                if h.click { if !t.set.is_empty() { did.push(Did::Set(t.set.iter().map(|(k, x)| (k.clone(), x.get(&e))).collect())); } for (x, f) in [(&t.open, Did::Open as fn(String) -> Did), (&t.copy, Did::Copy), (&t.timer, Did::Timer)] { if let Some(x) = x { did.push(f(x.get(&e).text())); } } }
            }
            ui.p.save(); ui.p.fade(f("fade", 1.0)); if push != 1.0 { ui.p.zoom_at(place.0 + place.2 / 2.0, place.1 + place.3 / 2.0, push); }
            match s.is {
                Is::Text => { ui.p.text(x, y, &words, if most > 0.0 { style().max(most) } else { style() }, c.mix(FOAM, 0.4 * over)); }
                Is::Box => { let (bw, bh) = (place.2, place.3); if bw > 0.0 && bh > 0.0 { let r = f("round", 0.0).clamp(0.0, bw.min(bh) / 2.0); let t = f("thick", 0.0); if t > 0.0 { ui.p.round_line(x + t / 2.0, y + t / 2.0, bw - t, bh - t, r, t, c); } else if r > 0.0 { ui.p.round(x, y, bw, bh, r, c); } else { ui.p.rect(x, y, bw, bh, c); } if over > 0.01 { ui.p.round(x, y, bw, bh, r, FOAM.a(0.1 * over)); } } }
                Is::Dot => ui.p.dot(x, y, r, c.mix(FOAM, 0.3 * over)),
                Is::Ring => { let t = f("thick", 6.0).clamp(0.5, 60.0); ui.p.circle(x, y, r, t, back); let v = clamp01(f("value", 0.0)); let v = if ui.live && !w.moves { clamp01(ui.spring(one, 2, v, SETTLE)) } else { v }; if v >= 0.999 { ui.p.circle(x, y, r, t, c); } else if v > 0.001 { ui.p.arc(x, y, r, v, t, c); } }
                Is::Bar => { let (bw, bh) = (place.2.max(1.0), place.3.max(1.0)); let v = clamp01(f("value", 0.0)); let v = if ui.live && !w.moves { clamp01(ui.spring(one, 2, v, SETTLE)) } else { v }; let cell = f("cell", 0.0); if cell >= 2.0 { pixels(ui, x, y, bw, bh, cell.min(40.0), v, c, back, None); } else { ui.p.round(x, y, bw, bh, bh / 2.0, back); if v > 0.0 { ui.p.round(x, y, (bw * v).max(bh), bh, bh / 2.0, c); } } }
                Is::Line => ui.p.line((x, y), (f("x2", 0.0), f("y2", 0.0)), f("thick", 2.0).clamp(0.3, 40.0), c),
                Is::Icon => ui.p.icon(icons::by_name(&s.text("icon", &e, "star")).unwrap_or(&icons::PUZZLE_PIECE), x, y, size, c.mix(FOAM, 0.4 * over)),
                Is::Pixels => { let k = f("cell", 6.0).clamp(1.0, 60.0); for (j, r) in s.rows.iter().enumerate() { for (q, ch) in r.chars().enumerate() { if let Some(d) = s.dyes.iter().find(|d| d.0 == ch) { let c = colour(&d.1.get(&e).text()); ui.p.rect(x + q as f32 * k, y + j as f32 * k, k + 0.15, k + 0.15, c); } } } }
                Is::Pebble => if pebble { pose = true; let k = ui.p.crisp(size); let t = if ui.still { 0.0 } else { now.t }; ui.p.pebble(sheet(&s.text("move", &e, "idle")), x, y, k, t); } else { ui.p.icon(&icons::PAW_PRINT, x, y - 40.0 * size, 40.0 * size, SLATE_3); },
                Is::Input => { let k = s.text("keep", &e, ""); let mut t = vars.get(&k).map(V::text).unwrap_or_default(); let hint = s.text("hint", &e, ""); let (ch, _, _) = ui.field(one, if hint.is_empty() { &k } else { &hint }, &mut t, &hint, x, y, f("w", 120.0).clamp(30.0, WIDE), 34.0, BODY, true); if ch { did.push(Did::Set(vec![(k, V::s(&t.chars().take(200).collect::<String>()))])); } }
            }
            if let Some(h) = hit { ui.outline(h, place.0, place.1, place.2, place.3, if matches!(s.is, Is::Dot | Is::Ring) { r } else { f("round", 6.0) }); } ui.p.restore();
        }
    } ui.p.restore();
    if pose && !ui.still { ui.later(1.0 / 12.0); } did
}
/// A small still picture of a widget with its example answers.
pub fn sample(ui: &mut Ui, w: &Widget, x: f32, y: f32, k: f32, awake: bool, pebble: bool) { let now = clock(if awake { ui.t } else { 2.6 }); let vars = w.vars(&HashMap::new(), &w.sample, now); let (live, calm) = (ui.live, ui.still); ui.live = false; ui.still = calm || !awake; ui.p.save(); ui.p.translate(x, y); ui.p.zoom(k, k); draw(ui, w, &vars, now, key(("sample", &w.id)), pebble); ui.p.restore(); ui.live = live; ui.still = calm; if awake && w.moves && !calm { ui.later(1.0 / 60.0); } }

impl Kelp {
    /// Reads the widgets that were added before.
    pub fn load_own(&mut self) {
        let mut all: Vec<Own> = std::fs::read_dir(sys::home().join("widgets")).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).filter_map(|e| std::fs::read_to_string(e.path()).ok()).filter_map(|s| Widget::parse(&s).ok()).map(Own::new).collect(); all.sort_by(|a, b| a.w.id.cmp(&b.w.id)); all.dedup_by(|a, b| a.w.id == b.w.id); all.truncate(MOST); self.own = all; self.arrange();
    }
    pub fn own_tabs(&self) -> Vec<String> { self.own.iter().map(Own::tab).collect() }
    /// The place in the island of a tab from the settings, and back.
    pub fn tab_of(&self, name: &str) -> Option<usize> { TABS.iter().position(|t| *t == name).map(|i| crate::island::MOVABLE[i]).or_else(|| self.own.iter().position(|o| o.tab() == name).map(|i| TAB_OWN + i)) }
    pub fn tab_name(&self, tab: usize) -> String { if tab >= TAB_OWN { self.own.get(tab - TAB_OWN).map(Own::tab).unwrap_or_default() } else { crate::island::MOVABLE.iter().position(|m| *m == tab).map(|i| TABS[i].to_string()).unwrap_or_default() } }
    pub fn has_tab(&self, tab: usize) -> bool { tab == TAB_NOTES || self.isle.order.contains(&tab) }
    /// Puts the tabs of the island in the order of the settings, without the ones that were taken out.
    pub fn arrange(&mut self) { let names = self.set.shown(&self.own_tabs()); self.isle.order = names.iter().filter_map(|n| self.tab_of(n)).collect(); if !self.has_tab(self.isle.tab) && !self.isle.open { self.isle.tab = self.isle.order.first().copied().unwrap_or(TAB_HOME); } }
    pub fn show_tab(&mut self, name: &str, on: bool) { let own = self.own_tabs(); if self.set.show(&own, name, on) { self.changed(); if !self.has_tab(self.isle.tab) { let first = self.isle.order.first().copied().unwrap_or(TAB_HOME); self.isle.turn(first); } } }
    /// Adds a widget, or a new version of one that is there. What it remembers stays.
    pub fn add_own(&mut self, w: Widget) -> Result<(), String> {
        let at = self.own.iter().position(|o| o.w.id == w.id); if at.is_none() && self.own.len() >= MOST { return Err(format!("There is room for {MOST} widgets. Remove one first.")); } if !self.demo && !sys::write(&format!("widgets/{}.json", w.id), w.source.as_bytes()) { return Err("Windows would not save the widget.".into()); }
        let name = format!("w:{}", w.id); let o = Own::new(w); match at { Some(i) => self.own[i] = o, None => self.own.push(o) } self.set.hidden.retain(|h| *h != name); if !self.set.tabs.contains(&name) { let mut t = self.set.arranged(&[]); for o in &self.own { let n = o.tab(); if !t.contains(&n) { t.push(n); } } self.set.tabs = t; } self.changed(); Ok(())
    }
    pub fn drop_own(&mut self, id: &str) {
        let Some(i) = self.own.iter().position(|o| o.w.id == id) else { return }; let here = self.isle.tab; self.own.remove(i); if !self.demo { for e in ["json", "keep"] { let _ = std::fs::remove_file(sys::home().join(format!("widgets/{id}.{e}"))); } } let name = format!("w:{id}"); self.set.tabs.retain(|t| *t != name); self.set.hidden.retain(|t| *t != name);
        if here >= TAB_OWN { self.isle.tab = if here == TAB_OWN + i { TAB_HOME } else if here > TAB_OWN + i { here - 1 } else { here }; } self.changed();
    }
    /// One of their widgets, in the open island.
    pub fn own_panel(&mut self, ui: &mut Ui, at: usize) {
        let Some(o) = self.own.get(at).cloned() else { return }; let now = clock(if ui.still || self.motion != Motion::Full { 2.6 } else { ui.t }); let vars = o.w.vars(&o.kept, &o.got, now); ui.p.save(); ui.p.translate(20.0, 48.0); let did = draw(ui, &o.w, &vars, now, key(("own", &o.w.id)), self.set.pebble); ui.p.restore();
        if ui.live { self.ask_own(ui, at, &vars, now); } if o.w.moves && !ui.still && self.motion == Motion::Full { ui.later(1.0 / 60.0); } else if o.w.ticks { ui.later(1.01 - (now.epoch.fract() as f32)); } else { ui.later(60.05 - now.second as f32); }
        for d in did { match d {
            Did::Set(v) => { let Some(o) = self.own.get_mut(at) else { return }; for (k, x) in v { if o.w.keep.contains_key(&k) { o.kept.insert(k, x); } } if !self.demo { self.own[at].save(); } ui.animate(); }
            Did::Open(u) => if u.starts_with("https://") && !self.demo { self.shut(false); defer(move || sys::launch(&u)); },
            Did::Copy(t) => if !self.demo { defer(move || { host::copy_text(&t); }); }, Did::Timer(t) => { if self.typed(&t) { self.isle.turn(crate::island::TAB_TIME); ui.animate(); } }
        } }
    }
    /// Asks for the answers that are missing or old. Typing in a field does not ask for every letter.
    fn ask_own(&mut self, ui: &mut Ui, at: usize, vars: &HashMap<String, V>, now: Now) {
        if self.demo { return; } let bus = self.bus.clone(); let o = &mut self.own[at]; let e = Env { vars, now, i: 0.0 }; let t = ui.t;
        for f in &o.w.fetch {
            let Some(url) = f.address(&e) else { continue }; let first = !o.asked.contains_key(&f.name); let a = o.asked.entry(f.name.clone()).or_insert((url.clone(), t, false)); if a.0 != url { *a = (url.clone(), t, false); }
            if !a.2 { if first || t - a.1 > 0.9 { a.2 = true; a.1 = t; fetch(&bus, &o.w.id, &f.name, url); } else { ui.later(0.3); } } else if t - a.1 > f.every { a.1 = t; fetch(&bus, &o.w.id, &f.name, url); } else { ui.later((f.every - (t - a.1)) as f32 + 0.1); }
        }
    }
    pub fn got_own(&mut self, id: &str, name: &str, url: &str, v: Option<serde_json::Value>) { let Some(o) = self.own.iter_mut().find(|o| o.w.id == id) else { return }; let Some(a) = o.asked.get_mut(name) else { return }; if a.0 != url { return; } match v { Some(v) => { o.got.insert(name.into(), V::from(&v)); } None => { o.got.remove(name); /* Again in a minute. */ let every = o.w.fetch.iter().find(|f| f.name == name).map_or(60.0, |f| f.every); a.1 += 60.0 - every; } } }
}
fn fetch(bus: &Bus, id: &str, name: &str, url: String) { if sys::hands_off() { return; } let (bus, id, name) = (bus.clone(), id.to_string(), name.to_string()); let _ = std::thread::Builder::new().name("widget".into()).stack_size(512 * 1024).spawn(move || { let v = net::page(&url); bus.send(Event::Got(id, name, url, v)); }); }
/// Reads a widget from a file, also when it sits in a chat someone saved.
pub fn from_file(path: &str) -> Result<Widget, String> { let n = std::fs::metadata(path).map_err(|e| e.to_string())?.len(); if n > 1 << 20 { return Err("That file is too large for a widget.".into()); } let s = std::fs::read_to_string(path).map_err(|_| "That file is not text.".to_string())?; kelp_core::widget::find(&s) }
pub fn save_as(id: String, source: String) { defer(move || { if let Some(f) = sys::pick_save(&format!("{id}.json")) { let ok = std::fs::write(&f, &source).is_ok(); with(|k| { k.prefs.done = if ok { "Saved. Send the file to a friend, or add it to the library on the Kelp website.".into() } else { "Windows would not save the file there.".into() }; }); host::wake(crate::app::SETTINGS); } }); }
