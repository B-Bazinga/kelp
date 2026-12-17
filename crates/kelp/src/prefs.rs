//! The first-launch window and the settings window, from design/mocks/06-first-launch-and-settings.png.
use crate::{app::{with, Kelp, SETTINGS}, net, panels::brand, sys};
use kelp_core::{agents::{self, Agent}, settings::{Motion, Place, Theme, Viz}, spring::{Spring, SETTLE, SURFACE}};
use kelp_ui::{gfx::key, host::{self, defer, Name, Spec}, icons::{self, Icon}, record::{self, Forest, Record}, scene::Scene, sprites, theme::*, ui::{id, id_n, Role}, Font, Key, Style, Ui};
use std::path::PathBuf;

pub const WELCOME: Name = "welcome";
const W: f32 = 980.0;
const H: f32 = 660.0;
const X: f32 = 264.0;
const R: f32 = 948.0;
const HEAD: Style = Style::new(Font::Bold, 15.5);
const NOTE: Style = Style::new(Font::Text, 14.0);
const LABEL: Style = Style::new(Font::Bold, 15.0);
const PAGES: [(&str, &Icon); 9] = [("General", &icons::GEAR_SIX), ("Shortcuts", &icons::LIGHTNING), ("Notifications", &icons::BELL), ("Music", &icons::VINYL_RECORD), ("Pouch", &icons::TOTE), ("Time", &icons::TIMER), ("Agents", &icons::TERMINAL_WINDOW), ("Pebble", &icons::PAW_PRINT), ("Performance", &icons::GAUGE)];
pub const AGENTS: usize = 6;

#[derive(Default)]
pub struct Prefs {
    pub page: usize, scroll: Option<Spring>, tall: f32, pub city: String, pub city_bad: bool, pub looking: bool, /** The shortcut that is being chosen. */ pub keys: Option<usize>, sure: bool, change: Option<Change>, scene: Option<Scene>, rec: Record, forest: Forest, pub startup: Option<bool>, linked: Option<[bool; 3]>, done: String,
}
struct Change { agent: Agent, path: PathBuf, before: String, after: String, lines: Vec<(bool, String)>, adding: bool }

pub fn open() { host::open(SETTINGS, Spec { title: "Kelp settings", w: W, h: H, layered: false, origin: (0, 0), scale: 1.0, caption: 44.0, cover: false }, true); }
pub fn open_at(page: usize) { with(|k| { k.prefs.page = page; k.prefs.scroll = None; k.prefs.change = None; }); open(); }
pub fn open_welcome() { host::open(WELCOME, Spec { title: "Welcome to Kelp", w: 720.0, h: 560.0, layered: false, origin: (0, 0), scale: 1.0, caption: 232.0, cover: false }, true); }

// ---------------------------------------------------------------- agents' own settings files
const HOOKED: [Agent; 3] = [Agent::Claude, Agent::Codex, Agent::Gemini];
fn helper() -> PathBuf { let d = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())).unwrap_or_default(); let a = d.join("bin").join("kelp.exe"); if a.exists() { a } else { d.join("kelp.exe") } }
fn text(p: &PathBuf) -> String { std::fs::read_to_string(p).unwrap_or_default() }
fn linked(a: Agent) -> bool { agents::connected(&text(&agents::config(a)), a) }
fn plan(a: Agent, adding: bool) -> Result<Change, String> { let path = agents::config(a); let before = text(&path); let after = if adding { agents::connect(&before, a, &helper().to_string_lossy())? } else { agents::disconnect(&before, a)? }; let lines = diff(&tidy(&before), &tidy(&after)); Ok(Change { agent: a, path, before, after, lines, adding }) }
/// The same file with even spacing, so that the comparison shows only real changes.
fn tidy(s: &str) -> String { serde_json::from_str::<serde_json::Value>(s).ok().and_then(|v| serde_json::to_string_pretty(&v).ok()).unwrap_or_else(|| s.into()) }
/// The changed lines with three lines of context around them.
fn diff(a: &str, b: &str) -> Vec<(bool, String)> {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect()); let (n, m) = (a.len(), b.len()); if n * m > 4_000_000 { return b.iter().map(|l| (false, l.to_string())).collect(); }
    let mut t = vec![0u32; (n + 1) * (m + 1)]; for i in (0..n).rev() { for j in (0..m).rev() { t[i * (m + 1) + j] = if a[i].trim_end_matches(',') == b[j].trim_end_matches(',') { t[(i + 1) * (m + 1) + j + 1] + 1 } else { t[(i + 1) * (m + 1) + j].max(t[i * (m + 1) + j + 1]) }; } }
    let (mut i, mut j, mut out) = (0, 0, vec![]); while i < n || j < m { if i < n && j < m && a[i].trim_end_matches(',') == b[j].trim_end_matches(',') { out.push((' ', b[j])); i += 1; j += 1; } else if j < m && (i == n || t[i * (m + 1) + j + 1] >= t[(i + 1) * (m + 1) + j]) { out.push(('+', b[j])); j += 1; } else { out.push(('-', a[i])); i += 1; } }
    let near = |i: usize| out[i.saturating_sub(2)..(i + 3).min(out.len())].iter().any(|l| l.0 != ' '); (0..out.len()).filter(|i| near(*i)).map(|i| (out[i].0 != ' ', format!("{} {}", out[i].0, out[i].1))).collect()
}
fn write(c: &Change) -> Result<(), String> {
    if sys::hands_off() { return Ok(()); }
    if text(&c.path) != c.before { return Err("That file changed a moment ago. Look at the change again.".into()); } if let Some(d) = c.path.parent() { let _ = std::fs::create_dir_all(d); }
    // Keep the file as it was, once, next to the original.
    let keep = c.path.with_extension("json.before-kelp"); if c.adding && !c.before.is_empty() && !keep.exists() { std::fs::write(&keep, &c.before).map_err(|e| e.to_string())?; }
    let tmp = c.path.with_extension("json.kelp-tmp"); std::fs::write(&tmp, &c.after).and_then(|_| std::fs::rename(&tmp, &c.path)).map_err(|e| format!("Windows would not save the file: {e}"))
}

impl Kelp {
    pub fn prefs(&mut self, win: Name, ui: &mut Ui) { if win == WELCOME { self.welcome(ui) } else { self.settings(ui) } }
    fn buttons(&mut self, ui: &mut Ui, win: Name, w: f32) {
        if ui.icon_button(id("close"), &icons::X, "Close", w - 23.0, 19.0, 12.0, 30.0, INK, false) { defer(move || { host::with_app(|a| a.closed(win)); }); }
        if ui.icon_button(id("small"), &icons::MINUS, "Minimise", w - 69.0, 19.0, 12.0, 30.0, INK, false) { defer(move || unsafe { if let Some(h) = host::hwnd(win) { let _ = windows::Win32::UI::WindowsAndMessaging::ShowWindow(h, windows::Win32::UI::WindowsAndMessaging::SW_MINIMIZE); } }); }
    }
    /// The moving cove with Pebble floating in it. Returns false if the pictures could not be read.
    fn cove(&mut self, ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, size: f32, top: f32) {
        let night = !self.set.pebble; let s = &mut self.prefs; if s.scene.is_none() { s.scene = Scene::new(night); } let Some(c) = &mut s.scene else { return }; c.night.aim(night as u8 as f32); c.step(ui.dt, ui.still); let line = c.draw(ui.p, x, y, w, h, size, top); let up = ui.spring(id("otter"), 0, self.set.pebble as u8 as f32, SURFACE);
        if up > 0.01 { let bob = if ui.still { 0.0 } else { (ui.t * 1.6).sin() as f32 * 3.0 }; ui.p.save(); ui.p.clip(x, y, w, h); let k = ui.p.crisp(size); ui.p.pebble(&sprites::FLOAT, x + w * 0.49, line + 10.0 * k + bob + (1.0 - up) * 150.0, k, if ui.still { 0.0 } else { ui.t }); ui.p.restore(); } if !ui.still { ui.later(1.0 / 60.0); }
    }

    fn welcome(&mut self, ui: &mut Ui) {
        self.cove(ui, 0.0, 0.0, 720.0, 232.0, 1.5, 40.0); if let Some(g) = ui.p.island(360.0, 140.0, 30.0, 15.0, 0.0) { ui.p.fill(&g, SLATE); } let t = if ui.still { 0.0 } else { ui.t }; if self.set.pebble { let k = ui.p.crisp(0.8); ui.p.pebble(sprites::SLEEP.little(), 324.0, 25.0, k, t); } else { ui.p.icon(&icons::MOON, 316.0, 15.0, 14.0, FOAM); } ui.p.text(417.0, 15.0, &sys::local().clock(), Style::new(Font::Time, 11.0).right(), FOAM);
        let night = !self.set.pebble; if !night { self.buttons(ui, WELCOME, 720.0); } else { if ui.icon_button(id("close"), &icons::X, "Close", 697.0, 19.0, 12.0, 30.0, FOAM, false) { defer(|| { host::with_app(|a| a.closed(WELCOME)); }); } }
        ui.p.text(34.0, 276.0, if self.set.pebble { "Hello, I’m Pebble" } else { "Welcome to Kelp" }, Style::new(Font::Sign, 36.0), INK);
        let start = *self.prefs.startup.get_or_insert_with(sys::starts_with_windows);
        if row(ui, 34.0, 686.0, 318.0, "Keep Pebble around", if self.set.pebble { "An otter who shows what Kelp is doing." } else { "Off. Kelp uses plain icons instead." }, false, |ui, y| ui.toggle(id("pebble"), "Keep Pebble around", 628.0, y - 17.0, self.set.pebble)) { self.set.pebble = !self.set.pebble; self.changed(); }
        if row(ui, 34.0, 686.0, 390.0, "Start with Windows", "Kelp waits at the top of your screen.", true, |ui, y| ui.toggle(id("startup"), "Start with Windows", 628.0, y - 17.0, start)) { self.prefs.startup = Some(!start); if !self.demo { sys::start_with_windows(!start); } }
        ui.p.text(34.0, 506.0, &format!("Open it any time with {}", self.set.shortcut), NOTE, MOSS);
        if ui.button(id("go"), "Start Kelp", 548.0, 478.0, 138.0, 56.0, INK, FOAM, Style::new(Font::Bold, 16.5)) { self.set.set_up = true; self.changed(); let t = ui.t; defer(move || { host::close(WELCOME); with(|k| { k.prefs.scene = None; k.open(crate::island::TAB_HOME, t); }); }); }
    }

    fn settings(&mut self, ui: &mut Ui) {
        ui.p.rect(0.0, 0.0, 232.0, H, FOG); ui.p.text(26.0, 40.0, "Kelp", Style::new(Font::Sign, 26.0), INK); let page = self.prefs.page; let at = ui.spring(id("page"), 0, page as f32 * 46.0, SURFACE); ui.p.round(14.0, 74.0 + at, 204.0, 42.0, 13.0, INK);
        for (i, (n, ic)) in PAGES.iter().enumerate() {
            let y = 74.0 + i as f32 * 46.0; let one = id_n("page", i as u64); let h = ui.hit_as(one, Role::Tab, n, "", Some(i == page), 14.0, y, 204.0, 42.0); let on = ui.spring(one, 0, (i == page) as u8 as f32, SETTLE); let hov = ui.spring(one, 1, (h.hover && i != page) as u8 as f32, SETTLE); if hov > 0.01 { ui.p.round(14.0, y, 204.0, 42.0, 13.0, INK.a(0.07 * hov)); }
            ui.p.icon(ic, 36.0, y + 21.0, 18.0, INK.mix(FOAM, on)); ui.p.text(56.0, y + 21.0, n, LABEL, INK.mix(FOAM, on)); ui.outline(h, 14.0, y, 204.0, 42.0, 13.0); if h.click && i != page { self.prefs.page = i; self.prefs.scroll = None; self.prefs.change = None; self.prefs.sure = false; if self.prefs.keys.take().is_some() { self.bind(); } self.prefs.done.clear(); ui.jump(id("in"), 0, 14.0, SURFACE); }
        }
        let (a, b) = self.usage.words(); ui.p.text(26.0, H - 48.0, &a, NOTE, MOSS); ui.p.text(26.0, H - 28.0, &b, NOTE, MOSS); ui.later(1.0);
        let one = id("quit"); let h = ui.hit(one, Role::Button, "Quit Kelp", 14.0, H - 118.0, 204.0, 42.0); let hov = ui.spring(one, 0, h.hover as u8 as f32, SETTLE); ui.p.round(14.0, H - 118.0, 204.0, 42.0, 13.0, CORAL.a(0.35 * hov)); ui.p.icon(&icons::POWER, 36.0, H - 97.0, 18.0, INK); ui.p.text(56.0, H - 97.0, "Quit Kelp", LABEL, INK); ui.outline(h, 14.0, H - 118.0, 204.0, 42.0, 13.0); if h.click && !self.demo { self.quit(); }
        let s = self.prefs.scroll.get_or_insert(Spring::new(0.0, SETTLE)); let most = (self.prefs.tall - H + 24.0).max(0.0); if ui.i.wheel != 0.0 && ui.i.mouse.is_some_and(|m| m.0 > 232.0) && self.prefs.change.is_none() { let to = (s.to - ui.i.wheel * 80.0).clamp(0.0, most); s.aim(to); } for (k, d) in [(Key::PageDown, 400.0), (Key::PageUp, -400.0)] { if ui.i.key(k) { let to = (s.to + d).clamp(0.0, most); s.aim(to); } } if ui.still { let to = s.to; s.jump(to); } else { s.step(ui.dt); } if !s.still() { ui.animate(); } let off = s.x;
        let slide = ui.spring(id("in"), 0, 0.0, SURFACE); ui.p.save(); ui.p.clip(232.0, 44.0, W - 232.0, H - 44.0); ui.hits_in(Some((232.0, 44.0, W - 232.0, H - 44.0))); ui.p.translate(0.0, slide - off); ui.p.text(X, 66.0, PAGES[page].0, Style::new(Font::Sign, 36.0), INK);
        let end = match page { 0 => self.general(ui), 1 => self.shortcuts(ui), 2 => self.notes_page(ui), 3 => self.music(ui), 4 => self.pouch_page(ui), 5 => self.time_page(ui), AGENTS => self.agents_page(ui), 7 => self.pebble_page(ui), _ => self.speed(ui) }; self.prefs.tall = end; ui.hits_in(None); ui.p.restore();
        if most > 1.0 { let t = (H - 60.0) * H / (H + most); ui.p.round(W - 8.0, 50.0 + (H - 60.0 - t) * off / most, 4.0, t, 2.0, INK.a(0.18)); } self.buttons(ui, SETTINGS, W);
        if self.prefs.keys.is_some() { self.catch_keys(ui); } else if ui.i.key(Key::Escape) { if self.prefs.change.is_some() { self.prefs.change = None; } else { defer(|| { host::with_app(|a| a.closed(SETTINGS)); }); } }
    }

    fn general(&mut self, ui: &mut Ui) -> f32 {
        let mut y = 104.0; let start = *self.prefs.startup.get_or_insert_with(sys::starts_with_windows); let mut hit = false;
        if row(ui, X, R, y, "Start with Windows", "Kelp runs quietly in the background. Closing this window does not stop it.", false, |ui, y| ui.toggle(id("startup"), "Start with Windows", R - 58.0, y - 17.0, start)) { self.prefs.startup = Some(!start); if !self.demo { sys::start_with_windows(!start); } } y += 78.0;
        let at = if self.set.spot.is_some() { 3 } else { self.set.place as usize }; if let Some(n) = row(ui, X, R, y, "Where it hangs", if at == 3 { "It stays where you dragged it." } else { "Or drag the island to any place on your screens." }, true, |ui, y| ui.segment(id("place"), "Place", &["Left", "Centre", "Right"], R, y - 23.0, at)) { self.set.place = [Place::Left, Place::Centre, Place::Right][n]; self.set.spot = None; self.place(); hit = true; } y += 78.0;
        let own = self.set.order() != [0, 1, 2, 3, 4, 5]; if row(ui, X, R, y, "Order of the tabs", if own { "Your own. Drag the icons in the open island to change it." } else { "Drag the icons in the open island to change it." }, true, |ui, y| own && ui.button(id("tabs back"), "Put back", R - 108.0, y - 21.0, 108.0, 42.0, FOG, INK, LABEL)) { self.set.set_order([0, 1, 2, 3, 4, 5]); hit = true; } y += 78.0;
        if row(ui, X, R, y, "Open when the pointer rests on it", "Otherwise Kelp opens with a click.", true, |ui, y| ui.toggle(id("hover"), "Open on hover", R - 58.0, y - 17.0, self.set.open_on_hover)) { self.set.open_on_hover ^= true; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Hide for full-screen apps", "Games, films and presentations get the whole screen.", true, |ui, y| ui.toggle(id("full"), "Hide in full screen", R - 58.0, y - 17.0, self.set.hide_in_fullscreen)) { self.set.hide_in_fullscreen ^= true; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Sounds", "A soft chime when a timer ends or an agent needs you.", true, |ui, y| ui.toggle(id("sounds"), "Sounds", R - 58.0, y - 17.0, self.set.sounds)) { self.set.sounds ^= true; hit = true; if self.set.sounds && !self.demo { sys::chime(); } } y += 78.0;
        let note = if self.prefs.city_bad { "No place with that name. Try the nearest city." } else { "Only the place goes to open-meteo.com. Empty turns it off." }; let mut c = if self.prefs.city.is_empty() && !self.set.city.is_empty() && ui.m.focus != Some(id("city")) { self.set.city.clone() } else { std::mem::take(&mut self.prefs.city) };
        let (ch, go, _) = row(ui, X, R, y, "Weather for", note, true, |ui, y| ui.field(id("city"), "City", &mut c, "City, then Enter", R - 220.0, y - 20.0, 220.0, 40.0, NOTE, false)); if ch { self.prefs.city_bad = false; } if go { if c.trim().is_empty() { self.set.weather = false; self.set.city.clear(); self.set.city_at = None; hit = true; } else if !self.prefs.looking { self.prefs.looking = true; net::city(&self.bus, c.trim().into()); } } if ch && c.is_empty() && self.set.weather { self.set.weather = false; self.set.city.clear(); self.set.city_at = None; hit = true; } self.prefs.city = c; y += 78.0;
        let unit = self.set.fahrenheit as usize; if self.set.weather { if let Some(n) = row(ui, X, R, y, "Temperature in", "", true, |ui, y| ui.segment(id("unit"), "Unit", &["Celsius", "Fahrenheit"], R, y - 23.0, unit)) { self.set.fahrenheit = n == 1; hit = true; } y += 78.0; }
        if hit { self.changed(); } y
    }
    fn shortcuts(&mut self, ui: &mut Ui) -> f32 {
        let mut y = 104.0; let mut pick = None; for (i, (title, note)) in [("Open Kelp", "Opens and closes the island."), ("Open the Pouch", "Everything you copied. Arrow keys choose, Enter takes."), ("Take a screenshot", "Drag over a part, click a window, or press Enter for everything.")].into_iter().enumerate() {
            let wait = self.prefs.keys == Some(i); let label = if wait { "Press the keys".to_string() } else { self.keys_for(i).to_string() }; let note = if !self.hotkey_ok[i] && self.prefs.keys.is_none() { "Another program already uses this one. Pick different keys." } else { note }; if row(ui, X, R, y, title, note, i > 0, |ui, y| { let w = ui.p.width(&label, LABEL) + 36.0; ui.button(id_n("keys", i as u64), &label, R - w, y - 21.0, w, 42.0, if wait { GOLD } else { FOG }, INK, LABEL) }) { pick = Some(i); } y += 78.0;
        }
        if let Some(i) = pick { if self.prefs.keys.take() == Some(i) { self.bind(); } else { self.prefs.keys = Some(i); self.unbind(); } }
        if row(ui, X, R, y, "Paste what I pick", "Enter in the Pouch also pastes into the program you came from.", true, |ui, y| ui.toggle(id("paste"), "Paste what I pick", R - 58.0, y - 17.0, self.set.paste_on_pick)) { self.set.paste_on_pick ^= true; self.changed(); } y += 92.0;
        ui.p.text(X, y, "In the open island", HEAD, INK); y += 30.0; for (a, b) in [("1 to 7", "go to a tab, counted from the left"), ("Space", "play and pause, or take the photo"), ("Esc", "close it")] { ui.p.round(X, y - 4.0, 110.0, 34.0, 11.0, FOG); ui.p.text(X + 14.0, y + 13.0, a, Style::new(Font::Time, 12.5), INK); ui.p.text(X + 126.0, y + 13.0, b, NOTE, MOSS); y += 42.0; } y + 20.0
    }
    /// Waits for a new shortcut.
    fn catch_keys(&mut self, ui: &mut Ui) {
        ui.later(0.03); let Some(i) = self.prefs.keys else { return }; unsafe { use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState; let held = |k: i32| GetAsyncKeyState(k) < 0; if held(0x1B) { self.prefs.keys = None; self.bind(); return; }
            let Some(k) = (0x30..0x5B).chain(0x70..0x7C).chain([0x20]).find(|k| held(*k)) else { return }; let mut s = String::new(); for (v, n) in [(0x5B, "Win+"), (0x11, "Ctrl+"), (0x12, "Alt+"), (0x10, "Shift+")] { if held(v) { s += n; } } s += &match k { 0x20 => "Space".to_string(), 0x70..=0x7B => format!("F{}", k - 0x6F), _ => (k as u8 as char).to_string() };
            if kelp_core::settings::shortcut(&s).is_some() && !(0..crate::app::HOTKEYS).any(|j| j != i && self.keys_for(j) == s) { self.prefs.keys = None; *match i { 0 => &mut self.set.shortcut, 1 => &mut self.set.pouch_shortcut, _ => &mut self.set.snip_shortcut } = s; self.bind(); self.changed(); } }
    }
    fn notes_page(&mut self, ui: &mut Ui) -> f32 {
        let mut y = 104.0; let mut hit = false; if row(ui, X, R, y, "Quiet", "New ones go straight to the list behind the bell.", false, |ui, y| ui.toggle(id("quiet"), "Quiet", R - 58.0, y - 17.0, self.set.quiet)) { self.set.quiet ^= true; hit = true; } y += 78.0;
        const S: [u32; 3] = [3, 5, 8]; let at = S.iter().position(|s| *s == self.set.notify_secs).unwrap_or(1); if let Some(n) = row(ui, X, R, y, "Show each one for", "It waits while your pointer is on it.", true, |ui, y| ui.segment(id("secs"), "Seconds", &["3 s", "5 s", "8 s"], R, y - 23.0, at)) { self.set.notify_secs = S[n]; hit = true; } y += 78.0;
        let s = &mut self.set; for (i, (title, note, on)) in [("Timers and alarms", "When one ends. Alarms still ring.", &mut s.notify_timers), ("Agents", "When one finishes, stops or needs you.", &mut s.notify_agents), ("Battery", "Once, at 15 percent.", &mut s.notify_battery), ("Things I copy", "Each time the Pouch keeps something.", &mut s.notify_copies), ("New songs", "The title, when a song starts.", &mut s.notify_songs)].into_iter().enumerate() { let v = *on; if row(ui, X, R, y, title, note, true, |ui, y| ui.toggle(id_n("notify", i as u64), title, R - 58.0, y - 17.0, v)) { *on = !v; hit = true; } y += 78.0; }
        if ui.button(id("try"), "Show one now", X, y + 14.0, 138.0, 42.0, FOG, INK, LABEL) { self.dismiss(); self.notify(crate::notes::From::Capture, "This is how one looks", "Rest on it, or click it", crate::island::Pose::Wave, true, crate::island::TAB_NOTES); } y += 74.0; if hit { self.changed(); } y
    }

    fn music(&mut self, ui: &mut Ui) -> f32 {
        let w = (R - X - 28.0) / 3.0; let t = ui.t; let beat: Vec<f32> = (0..32).map(|i| { let f = i as f32; let t = if ui.still { 1.0 } else { t as f32 }; ((0.4 + 0.34 * (t * 2.1 + f * 0.55).sin() * (t * 1.3 + f * 0.21).sin()) * (1.0 - f / 70.0)).max(0.0) }).collect(); self.prefs.rec.out.aim(1.0); self.prefs.rec.step(if ui.still { 0.0 } else { ui.dt }, true); if !ui.still { ui.later(1.0 / 60.0); } let mut hit = false;
        for (i, n) in ["Ring", "Tide", "Kelp"].iter().enumerate() {
            let x = X + i as f32 * (w + 14.0); let one = id_n("viz", i as u64); let on = self.set.viz as usize == i; let h = ui.hit_as(one, Role::Radio, n, "", Some(on), x, 104.0, w, 150.0); let f = ui.spring(one, 0, on as u8 as f32, SETTLE); let lift = ui.spring(one, 1, h.hover as u8 as f32, SURFACE); if f > 0.01 { ui.p.round_line(x - 5.0, 99.0, w + 10.0, 160.0, 19.0, 3.0, GOLD.a(f)); }
            ui.p.save(); ui.p.clip_round(x, 104.0, w, 150.0, 14.0); ui.p.rect(x, 104.0, w, 150.0, SLATE); ui.p.translate(x, 104.0); let (cx, cy) = (w / 2.0, 80.0 - lift * 3.0); let pic = self.cover_pic(ui).or_else(|| ui.p.pic(key("sample"), || kelp_ui::gfx::decode(include_bytes!("../../../assets/scenes/cover_low_tide.png"), 400)));
            match i { 0 => {} 1 => record::tide(ui.p, w, 150.0, &beat, t, MINT, 1.6), _ => self.prefs.forest.draw(ui.p, w, 150.0, &beat[..30], t, ui.dt, (-9.0, 0.0), 1.0) } let x0 = cx - 17.0; if i == 0 { record::ring(ui.p, x0 + 80.0 * record::SLIDE, cy, 40.0, &beat, GOLD, 1.0); } self.prefs.rec.draw(ui.p, pic.as_ref(), x0 + 80.0 * record::SLIDE, cy, 78.0); if let Some(c) = &pic { ui.p.cover(c, x0 - 40.0, cy - 40.0, 80.0, 80.0, 10.0, 0.5); } ui.p.text(14.0, 20.0, n, LABEL, FOAM); ui.p.restore(); ui.outline(h, x, 104.0, w, 150.0, 14.0); if h.click { self.set.viz = [Viz::Ring, Viz::Tide, Viz::Kelp][i]; hit = true; }
        }
        ui.p.text(X, 286.0, "Scene behind the music", LABEL, INK); let w = (R - X - 48.0) / 5.0;
        for (i, th) in Theme::ALL.into_iter().enumerate() {
            let (x, y) = (X + i as f32 * (w + 12.0), 306.0); let one = id_n("scene", i as u64); let on = self.set.theme == th; let h = ui.hit_as(one, Role::Radio, th.name(), "", Some(on), x, y, w, 92.0); let f = ui.spring(one, 0, on as u8 as f32, SETTLE); if f > 0.01 { ui.p.round_line(x - 4.0, y - 4.0, w + 8.0, 74.0, 16.0, 3.0, GOLD.a(f)); }
            let pic = match kelp_ui::stage::art(th) { Some(a) => ui.p.pic(key(("scene", i)), || kelp_ui::gfx::decode(a, 4096).map(|mut p| { for q in p.data.chunks_exact_mut(4) { q[3] = 255; } p.crop(560, 110, 290, 185) })), None => self.cover_pic(ui).or_else(|| ui.p.pic(key("sample"), || kelp_ui::gfx::decode(include_bytes!("../../../assets/scenes/cover_low_tide.png"), 400))) };
            if let Some(p) = pic { if th == Theme::Cover { ui.p.cover_smooth(&p, x, y, w, 66.0, 12.0); ui.p.round(x, y, w, 66.0, 12.0, SLATE.a(0.45)); } else { ui.p.cover_smooth(&p, x, y, w, 66.0, 12.0); } } ui.p.text(x + w / 2.0, y + 82.0, if th == Theme::Cover { "From the cover" } else { th.name() }, NOTE.centre().max(w + 8.0), INK); ui.outline(h, x, y, w, 66.0, 12.0); if h.click { self.set.theme = th; hit = true; }
        }
        let mut y = 420.0; let at = !self.set.record as usize; if let Some(n) = row(ui, X, R, y, "Show music as", "The record spins and can be scratched. The cover is just the cover.", true, |ui, y| ui.segment(id("as"), "Show music as", &["Record", "Cover"], R, y - 23.0, at)) { self.set.record = n == 0; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Move with the sound", "Off keeps the picture still and uses less power.", true, |ui, y| ui.toggle(id("react"), "Move with the sound", R - 58.0, y - 17.0, self.set.react_to_sound)) { self.set.react_to_sound ^= true; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Show lyrics", "Asks lrclib.net for the words, using the song title and artist.", true, |ui, y| ui.toggle(id("lyrics"), "Show lyrics", R - 58.0, y - 17.0, self.set.lyrics)) { self.set.lyrics ^= true; hit = true; } y += 78.0; if hit { self.changed(); } y
    }

    fn pouch_page(&mut self, ui: &mut Ui) -> f32 {
        let mut y = 104.0; let mut hit = false; if row(ui, X, R, y, "Keep what I copy", "Saved on this PC only, and locked to your Windows account.", false, |ui, y| ui.toggle(id("clip"), "Keep what I copy", R - 58.0, y - 17.0, self.set.clipboard)) { self.set.clipboard ^= true; hit = true; } y += 78.0;
        const DAYS: [u32; 4] = [7, 30, 90, 0]; let at = DAYS.iter().position(|d| *d == self.set.clipboard_days).unwrap_or(1); if let Some(n) = row(ui, X, R, y, "Forget after", "Pinned things stay.", true, |ui, y| ui.segment(id("days"), "Forget after", &["7 days", "30 days", "90 days", "Never"], R, y - 23.0, at)) { self.set.clipboard_days = DAYS[n]; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Photos and screenshots", "Also save them in Pictures, in a folder called Kelp.", true, |ui, y| ui.toggle(id("captures"), "Also save in Pictures", R - 58.0, y - 17.0, self.set.save_captures)) { self.set.save_captures ^= true; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Never copy from", "Password managers are already skipped. Add any other program here.", true, |ui, y| ui.button(id("skip"), "Add a program", R - 136.0, y - 21.0, 136.0, 42.0, FOG, INK, LABEL)) && !self.demo { defer(|| { if let Some(p) = sys::pick_program() { with(|k| { let n = agents::folder_name(&p); if !k.set.clipboard_skip_apps.contains(&n) { k.set.clipboard_skip_apps.push(n); k.changed(); } }); } }); } y += 74.0;
        let mut gone = None; let mut x = X; for (i, a) in self.set.clipboard_skip_apps.iter().enumerate() { let w = ui.p.width(a, NOTE) + 44.0; if x + w > R { x = X; y += 42.0; } ui.p.round(x, y, w, 34.0, 11.0, FOG); ui.p.text(x + 14.0, y + 17.0, a, NOTE, INK); if ui.icon_button(id_n("unskip", i as u64), &icons::X, &format!("Remove {a}"), x + w - 17.0, y + 17.0, 10.0, 24.0, INK, false) { gone = Some(i); } x += w + 8.0; } if let Some(i) = gone { self.set.clipboard_skip_apps.remove(i); hit = true; } if !self.set.clipboard_skip_apps.is_empty() { y += 48.0; }
        let loose = self.pouch.items.iter().filter(|i| !i.pinned).count(); let sure = self.prefs.sure; let note = if sure { format!("This removes {loose} things for good. Your files themselves are not touched.") } else { format!("{} things in the Pouch, {} of them pinned.", self.pouch.items.len(), self.pouch.items.len() - loose) }; if row(ui, X, R, y, "Empty the Pouch", &note, true, |ui, y| ui.button(id("clear"), if sure { "Yes, empty it" } else { "Empty it" }, R - 136.0, y - 21.0, 136.0, 42.0, if sure { GARIBALDI } else { FOG }, INK, LABEL)) { if sure { self.pouch.clear(); self.save_pouch(); self.prefs.sure = false; } else if loose > 0 { self.prefs.sure = true; } } y += 78.0; if hit { self.changed(); } y
    }
    fn time_page(&mut self, ui: &mut Ui) -> f32 {
        let mut y = 104.0; let mut hit = false; const F: [u32; 5] = [15, 25, 30, 45, 60]; let at = F.iter().position(|d| *d == self.set.focus_minutes).unwrap_or(1); if let Some(n) = row(ui, X, R, y, "Focus for", "Minutes in one round.", false, |ui, y| ui.segment(id("focus"), "Focus minutes", &["15", "25", "30", "45", "60"], R, y - 23.0, at)) { self.set.focus_minutes = F[n]; hit = true; } y += 78.0;
        const B: [u32; 4] = [5, 10, 15, 20]; let at = B.iter().position(|d| *d == self.set.break_minutes).unwrap_or(0); if let Some(n) = row(ui, X, R, y, "Break for", "Minutes between rounds.", true, |ui, y| ui.segment(id("break"), "Break minutes", &["5", "10", "15", "20"], R, y - 23.0, at)) { self.set.break_minutes = B[n]; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Sounds", "Timers and alarms ring until you look. This is the same switch as in General.", true, |ui, y| ui.toggle(id("sounds"), "Sounds", R - 58.0, y - 17.0, self.set.sounds)) { self.set.sounds ^= true; hit = true; } y += 92.0;
        ui.p.text(X, y, "Type a timer in your own words", HEAD, INK); y += 30.0; for (a, b) in [("25m tea", "a countdown called Tea"), ("1h30 bread", "an hour and a half"), ("at 17:30 call Mara", "an alarm"), ("90s", "a minute and a half")] { ui.p.round(X, y - 4.0, 190.0, 34.0, 11.0, FOG); ui.p.text(X + 14.0, y + 13.0, a, Style::new(Font::Time, 12.5), INK); ui.p.text(X + 206.0, y + 13.0, b, NOTE, MOSS); y += 42.0; } ui.p.text(X, y + 14.0, "In a terminal, kelp timer 25m tea does the same.", NOTE, MOSS); if hit { self.changed(); } y + 50.0
    }

    fn agents_page(&mut self, ui: &mut Ui) -> f32 {
        if self.prefs.change.is_some() { return self.agent_change(ui); } let on = *self.prefs.linked.get_or_insert_with(|| if self.demo { [false; 3] } else { HOOKED.map(linked) });
        ui.p.block(X, 96.0, "Kelp can show what your coding agents are doing in their own terminals, and let you answer when they ask for permission. It never answers for you.", NOTE.wrap(R - X, 2, 21.0), MOSS); let mut y = 152.0;
        for (i, a) in HOOKED.into_iter().enumerate() {
            let have = self.isle.has(a); let note = if !have { "Not found on this PC." } else if on[i] { match a { Agent::Codex => "Connected. In Codex, type /hooks once and approve them.", Agent::Gemini => "Connected. Shows progress; you answer in the terminal.", _ => "Connected. New sessions show up in the island." } } else { match a { Agent::Gemini => "Shows progress. Gemini only takes answers in its terminal.", _ => "Shows progress and lets you answer from the island." } };
            let act = row(ui, X + 46.0, R, y, a.name(), note, i > 0, |ui, y| have && ui.button(id_n("link", i as u64), if on[i] { "Disconnect" } else { "Connect" }, R - 122.0, y - 21.0, 122.0, 42.0, if on[i] { FOG } else { INK }, if on[i] { INK } else { FOAM }, LABEL)); ui.p.icon(brand(a), X + 16.0, y + 36.0, 24.0, if have { INK } else { MOSS.a(0.6) }); if act { match plan(a, !on[i]) { Ok(c) => { self.prefs.change = Some(c); self.prefs.done.clear(); self.prefs.scroll = None; } Err(e) => self.prefs.done = e } } y += 78.0;
        }
        row(ui, X + 46.0, R, y, "OpenCode", if self.isle.has(Agent::OpenCode) { "Start it from the Agents tab of the island." } else { "Not found on this PC." }, true, |_, _| ()); ui.p.icon(&icons::TERMINAL_WINDOW, X + 16.0, y + 36.0, 24.0, if self.isle.has(Agent::OpenCode) { INK } else { MOSS.a(0.6) }); y += 86.0;
        if !self.prefs.done.is_empty() { ui.p.round(X, y, R - X, 46.0, 13.0, FOG); ui.p.text(X + 16.0, y + 23.0, &self.prefs.done.clone(), NOTE.max(R - X - 32.0), INK); y += 58.0; }
        ui.p.block(X, y, "Kelp talks to its helper over a private line that only your Windows account can open. Commands, prompts and answers stay on this PC. You can also start a new session from the island, with the open Agent Client Protocol.", NOTE.wrap(R - X, 3, 21.0), MOSS); y + 80.0
    }
    /// Nothing is written before the person has seen exactly what changes.
    fn agent_change(&mut self, ui: &mut Ui) -> f32 {
        let c = self.prefs.change.as_ref().unwrap(); let adding = c.adding; ui.p.text(X, 108.0, &format!("{} {}", if adding { "Connect" } else { "Disconnect" }, c.agent.name()), Style::new(Font::Bold, 18.0), INK); ui.p.text(X, 134.0, &format!("{} {}", if adding { "Adds these lines to" } else { "Removes these lines from" }, if self.demo { "~\\.claude\\settings.json".into() } else { c.path.to_string_lossy().into_owned() }), NOTE.max(R - X), MOSS);
        ui.p.round(X, 156.0, R - X, 400.0, 14.0, SLATE); let s = Style::new(Font::Time, 11.0); let rows = 21; let most = c.lines.len().saturating_sub(rows); if ui.over(X, 156.0, R - X, 400.0) && ui.i.wheel != 0.0 { let v = self.isle.list_at as i32 - (ui.i.wheel * 3.0) as i32; self.isle.list_at = v.clamp(0, most as i32) as usize; } let at = self.isle.list_at.min(most); ui.p.save(); ui.p.clip(X, 160.0, R - X, 392.0);
        for (i, (new, l)) in c.lines.iter().skip(at).take(rows).enumerate() { let y = 174.0 + i as f32 * 18.0; if *new { ui.p.rect(X, y - 9.0, R - X, 18.0, if adding { MINT.a(0.13) } else { CORAL.a(0.13) }); } ui.p.text(X + 16.0, y, l, s.max(R - X - 32.0), if *new { if adding { MINT } else { CORAL } } else { MIST }); } ui.p.restore(); if most > 0 { let t = 392.0 * rows as f32 / c.lines.len() as f32; ui.p.round(R - 9.0, 160.0 + (392.0 - t) * at as f32 / most as f32, 4.0, t, 2.0, MOSS); }
        let same = c.before == c.after; if ui.button(id("write"), if adding { "Add them" } else { "Remove them" }, X, 576.0, 136.0, 46.0, if same { FOG } else { INK }, if same { MOSS } else { FOAM }, LABEL) && !same && !self.demo {
            let r = write(self.prefs.change.as_ref().unwrap()); let c = self.prefs.change.take().unwrap(); self.prefs.linked = None; self.isle.list_at = 0; self.prefs.done = match r { Ok(()) if adding => match c.agent { Agent::Codex => "Done. Start Codex, type /hooks and approve them once.".into(), a => format!("Done. Start a new {} session to see it here.", a.name()) }, Ok(()) => format!("Done. {} is as it was.", c.agent.name()), Err(e) => e }; return H; }
        if ui.button(id("no"), "Cancel", X + 146.0, 576.0, 104.0, 46.0, FOG, INK, LABEL) { self.prefs.change = None; self.isle.list_at = 0; } if adding { ui.p.text(X + 268.0, 599.0, "Everything else stays. A copy of the old file is kept next to it.", NOTE, MOSS); } H - 24.0
    }

    fn pebble_page(&mut self, ui: &mut Ui) -> f32 {
        ui.p.save(); ui.p.clip_round(X, 100.0, R - X, 220.0, 18.0); self.cove(ui, X, 100.0, R - X, 220.0, 1.5, 48.0); ui.p.restore(); let mut y = 334.0;
        if row(ui, X, R, y, "Keep Pebble around", if self.set.pebble { "An otter who shows what Kelp is doing." } else { "Off. Kelp uses plain icons instead." }, false, |ui, y| ui.toggle(id("pebble"), "Keep Pebble around", R - 58.0, y - 17.0, self.set.pebble)) { self.set.pebble ^= true; self.changed(); } y += 92.0;
        let list = [(&sprites::SLEEP, "Quiet"), (&sprites::DANCE, "Music"), (&sprites::WORK, "Agent busy"), (&sprites::WAVE, "Needs you"), (&sprites::GROOVE, "Done")]; let w = (R - X - 48.0) / 5.0; for (i, (s, n)) in list.into_iter().enumerate() { let x = X + i as f32 * (w + 12.0); ui.p.round(x, y, w, 132.0, 14.0, FOG); if self.set.pebble { let k = ui.p.crisp(0.8); ui.p.pebble(s, x + w / 2.0, y + 96.0, k, if ui.still { 0.0 } else { ui.t }); } else { ui.p.icon([&icons::MOON, &icons::MUSIC_NOTES, &icons::TERMINAL_WINDOW, &icons::BELL, &icons::CHECK][i], x + w / 2.0, y + 58.0, 34.0, INK); } ui.p.text(x + w / 2.0, y + 115.0, n, NOTE.centre(), INK); } y + 150.0
    }
    fn speed(&mut self, ui: &mut Ui) -> f32 {
        let mut hit = false; for (i, (n, l)) in [(format!("{:.0} MB", self.usage.mb.max(1.0)), "memory in use now"), (format!("{:.1}%", self.usage.cpu), "of your processor now")].into_iter().enumerate() { let x = X + i as f32 * 348.0; ui.p.round(x, 100.0, 336.0, 104.0, 16.0, FOG); ui.p.text(x + 20.0, 140.0, &n, Style::new(Font::Sign, 38.0), INK); ui.p.text(x + 20.0, 178.0, l, NOTE, MOSS); }
        let names = ["Full", "Light", "Still"]; let all = [Motion::Full, Motion::Light, Motion::Still]; let mut y = 218.0; let at = self.set.motion as usize; if let Some(n) = row(ui, X, R, y, "Motion", "Full motion, gentler motion, or none.", false, |ui, y| ui.segment(id("motion"), "Motion", &names, R, y - 23.0, at)) { self.set.motion = all[n]; hit = true; } y += 78.0;
        let at = self.set.motion_on_battery as usize; if let Some(n) = row(ui, X, R, y, "On battery", "Light stops the dancing and keeps the transitions.", true, |ui, y| ui.segment(id("battery"), "Motion on battery", &names, R, y - 23.0, at)) { self.set.motion_on_battery = all[n]; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Where Kelp keeps things", "Settings, timers and the locked Pouch, in one folder.", true, |ui, y| ui.button(id("data"), "Open folder", R - 122.0, y - 21.0, 122.0, 42.0, FOG, INK, LABEL)) && !self.demo { let d = sys::home(); let _ = std::fs::create_dir_all(&d); sys::launch(&d.to_string_lossy()); } y += 92.0;
        ui.p.block(X, y, "Kelp has no account, no tracking and no server. It goes online only for lyrics and weather, and only after you turn those on.", NOTE.wrap(R - X, 2, 21.0), MOSS); ui.p.text(X, y + 62.0, concat!("Version ", env!("CARGO_PKG_VERSION")), NOTE, MOSS); if hit { self.changed(); } y + 90.0
    }
}

/// A title, a line of explanation, and a control centred on the right. `line` draws a rule above.
fn row<T>(ui: &mut Ui, x: f32, r: f32, y: f32, title: &str, note: &str, line: bool, f: impl FnOnce(&mut Ui, f32) -> T) -> T {
    if line { ui.p.rect(x, y, r - x, 1.0, INK.a(0.1)); } if note.is_empty() { ui.p.text(x, y + 38.0, title, HEAD, INK); } else { ui.p.text(x, y + 27.0, title, HEAD, INK); ui.p.text(x, y + 49.0, note, NOTE.max(r - x - 90.0), MOSS); } f(ui, y + 38.0)
}

#[cfg(test)]
mod tests {
    use super::diff;
    #[test]
    fn shows_only_what_changes() { let d = diff("{\n  \"a\": 1\n}\n", "{\n  \"a\": 1,\n  \"b\": 2\n}\n"); assert_eq!(d.iter().filter(|l| l.0).map(|l| l.1.as_str()).collect::<Vec<_>>(), ["+   \"b\": 2"]); assert!(diff("x", "x").is_empty()); }
}
