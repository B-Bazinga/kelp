//! The first-launch window and the settings window.
use crate::{app::{with, Kelp, SETTINGS}, ask, net, own, panels::{brand, own_face}, sys};
use kelp_core::{agents::{self, Agent}, settings::{Drift, Motion, OwnScene, Part, Place, Theme, Viz, TABS}, spring::{Spring, SETTLE, SURFACE}, widget::Widget};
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
const PAGES: [(&str, &Icon); 10] = [("General", &icons::GEAR_SIX), ("Widgets", &icons::PUZZLE_PIECE), ("Shortcuts", &icons::LIGHTNING), ("Notifications", &icons::BELL), ("Music", &icons::VINYL_RECORD), ("Pouch", &icons::TOTE), ("Time", &icons::TIMER), ("Agents", &icons::TERMINAL_WINDOW), ("Pebble", &icons::PAW_PRINT), ("Performance", &icons::GAUGE)];
pub const WIDGETS: usize = 1;
pub const AGENTS: usize = 7;

#[derive(Default)]
pub struct Prefs {
    pub page: usize, scroll: Option<Spring>, tall: f32, pub city: String, pub city_bad: bool, pub looking: bool, /** The shortcut that is being chosen. */ pub keys: Option<usize>, sure: bool, change: Option<Change>, scene: Option<Scene>, rec: Record, forest: Forest, pub startup: Option<bool>, linked: Option<[bool; 3]>, pub done: String, pub make: Make, /** The library, read when it is first shown. */ lib: Option<Vec<Widget>>, kind: usize, looking_up: Option<bool>, /** A widget or scene that is about to be removed. */ going: String,
}
/// A widget on its way in: asked for, or opened from a file.
#[derive(Default)]
pub struct Make { pub want: String, pub busy: Option<f64>, ticket: u64, pub got: Option<Widget>, pub trouble: String, /** It came from Claude, so it can be changed by asking. */ by_claude: bool }
impl Prefs {
    pub fn made(&mut self, n: u64, r: Result<Box<Widget>, String>) { let m = &mut self.make; if m.ticket != n || m.busy.take().is_none() { return; } match r { Ok(w) => { m.got = Some(*w); m.trouble.clear(); m.want.clear(); m.by_claude = true; } Err(e) => m.trouble = e } }
    pub fn came(&mut self, v: Option<Vec<Widget>>) { self.looking_up = Some(v.is_some()); if let Some(v) = v { let l = self.lib.get_or_insert_with(own::library); for w in v { match l.iter().position(|o| o.id == w.id) { Some(i) => l[i] = w, None => l.push(w) } } } }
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
            ui.p.icon(ic, 36.0, y + 21.0, 18.0, INK.mix(FOAM, on)); ui.p.text(56.0, y + 21.0, n, LABEL, INK.mix(FOAM, on)); ui.outline(h, 14.0, y, 204.0, 42.0, 13.0); if h.click && i != page { self.prefs.page = i; self.prefs.scroll = None; self.prefs.change = None; self.prefs.sure = false; if self.prefs.keys.take().is_some() { self.bind(); } self.prefs.done.clear(); self.prefs.going.clear(); ui.jump(id("in"), 0, 14.0, SURFACE); }
        }
        let (a, b) = self.usage.words(); ui.p.text(26.0, H - 48.0, &a, NOTE, MOSS); ui.p.text(26.0, H - 28.0, &b, NOTE, MOSS); ui.later(1.0);
        let one = id("quit"); let h = ui.hit(one, Role::Button, "Quit Kelp", 14.0, H - 118.0, 204.0, 42.0); let hov = ui.spring(one, 0, h.hover as u8 as f32, SETTLE); ui.p.round(14.0, H - 118.0, 204.0, 42.0, 13.0, CORAL.a(0.35 * hov)); ui.p.icon(&icons::POWER, 36.0, H - 97.0, 18.0, INK); ui.p.text(56.0, H - 97.0, "Quit Kelp", LABEL, INK); ui.outline(h, 14.0, H - 118.0, 204.0, 42.0, 13.0); if h.click && !self.demo { self.quit(); }
        let s = self.prefs.scroll.get_or_insert(Spring::new(0.0, SETTLE)); let most = (self.prefs.tall - H + 24.0).max(0.0); if ui.i.wheel != 0.0 && ui.i.mouse.is_some_and(|m| m.0 > 232.0) && self.prefs.change.is_none() { let to = (s.to - ui.i.wheel * 80.0).clamp(0.0, most); s.aim(to); } for (k, d) in [(Key::PageDown, 400.0), (Key::PageUp, -400.0)] { if ui.i.key(k) { let to = (s.to + d).clamp(0.0, most); s.aim(to); } } if ui.still { let to = s.to; s.jump(to); } else { s.step(ui.dt); } if !s.still() { ui.animate(); } let off = s.x;
        let slide = ui.spring(id("in"), 0, 0.0, SURFACE); ui.p.save(); ui.p.clip(232.0, 44.0, W - 232.0, H - 44.0); ui.hits_in(Some((232.0, 44.0, W - 232.0, H - 44.0))); ui.p.translate(0.0, slide - off); ui.p.text(X, 66.0, PAGES[page].0, Style::new(Font::Sign, 36.0), INK);
        let end = match page { 0 => self.general(ui), WIDGETS => self.widgets(ui), 2 => self.shortcuts(ui), 3 => self.notes_page(ui), 4 => self.music(ui), 5 => self.pouch_page(ui), 6 => self.time_page(ui), AGENTS => self.agents_page(ui), 8 => self.pebble_page(ui), _ => self.speed(ui) }; self.prefs.tall = end; ui.hits_in(None); ui.p.restore();
        if most > 1.0 { let t = (H - 60.0) * H / (H + most); ui.p.round(W - 8.0, 50.0 + (H - 60.0 - t) * off / most, 4.0, t, 2.0, INK.a(0.18)); } self.buttons(ui, SETTINGS, W);
        if self.prefs.keys.is_some() { self.catch_keys(ui); } else if ui.i.key(Key::Escape) { if self.prefs.change.is_some() { self.prefs.change = None; } else { defer(|| { host::with_app(|a| a.closed(SETTINGS)); }); } }
    }

    fn general(&mut self, ui: &mut Ui) -> f32 {
        let mut y = 104.0; let start = *self.prefs.startup.get_or_insert_with(sys::starts_with_windows); let mut hit = false;
        if row(ui, X, R, y, "Start with Windows", "Kelp runs quietly in the background. Closing this window does not stop it.", false, |ui, y| ui.toggle(id("startup"), "Start with Windows", R - 58.0, y - 17.0, start)) { self.prefs.startup = Some(!start); if !self.demo { sys::start_with_windows(!start); } } y += 78.0;
        let at = if self.set.spot.is_some() { 3 } else { self.set.place as usize }; if let Some(n) = row(ui, X, R, y, "Where it hangs", if at == 3 { "It stays where you dragged it." } else { "Or drag the island to any place on your screens." }, true, |ui, y| ui.segment(id("place"), "Place", &["Left", "Centre", "Right"], R, y - 23.0, at)) { self.set.place = [Place::Left, Place::Centre, Place::Right][n]; self.set.spot = None; self.place(); hit = true; } y += 78.0;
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
        ui.p.text(X, y, "In the open island", HEAD, INK); y += 30.0; for (a, b) in [("1 to 9", "go to a tab, counted from the left"), ("Space", "play and pause, or take the photo"), ("Esc", "close it")] { ui.p.round(X, y - 4.0, 110.0, 34.0, 11.0, FOG); ui.p.text(X + 14.0, y + 13.0, a, Style::new(Font::Time, 12.5), INK); ui.p.text(X + 126.0, y + 13.0, b, NOTE, MOSS); y += 42.0; } y + 20.0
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
        ui.p.text(X, 286.0, "Scene behind the music", LABEL, INK); let w = (R - X - 48.0) / 5.0; let all = self.scenes(); let mut y = 306.0; let mut pick = None;
        for i in 0..=all.len() {
            let (x, y0) = (X + (i % 5) as f32 * (w + 12.0), 306.0 + (i / 5) as f32 * 102.0); y = y0; let one = id_n("scene", i as u64);
            let Some((th, file)) = all.get(i) else { // The last tile takes a new picture.
                let h = ui.hit(one, Role::Button, "Add your own picture", x, y, w, 92.0); let f = ui.spring(one, 1, h.hover as u8 as f32, SETTLE); ui.p.round(x, y, w, 66.0, 12.0, FOG.mix(INK, 0.08 * f)); ui.p.icon(&icons::PLUS, x + w / 2.0, y + 33.0, 20.0, INK); ui.p.text(x + w / 2.0, y + 82.0, "Your picture", NOTE.centre(), INK); ui.outline(h, x, y, w, 66.0, 12.0);
                if h.click && !self.demo { defer(|| { if let Some(p) = sys::pick_file(windows::core::w!("Pictures"), windows::core::w!("*.png;*.jpg;*.jpeg;*.jfif;*.webp;*.gif;*.bmp;*.tif;*.tiff;*.heic;*.heif;*.avif;*.jxr")) { with(|k| k.add_scene(&p)); } }); } continue; };
            let own = self.set.scenes.iter().find(|s| *th == Theme::Own && s.file == *file).cloned(); let name = own.as_ref().map_or(th.name().to_string(), |o| o.name.clone()); let on = self.set.theme == *th && (*th != Theme::Own || self.set.own_scene == *file); let h = ui.hit_as(one, Role::Radio, &name, "", Some(on), x, y, w, 92.0); let f = ui.spring(one, 0, on as u8 as f32, SETTLE); if f > 0.01 { ui.p.round_line(x - 4.0, y - 4.0, w + 8.0, 74.0, 16.0, 3.0, GOLD.a(f)); }
            let pic = if own.is_some() { ui.p.pic(key(("own scene", file)), || kelp_ui::gfx::decode_file(&sys::home().join("scenes").join(file).to_string_lossy(), 420)) } else { match kelp_ui::stage::art(*th) { Some(a) => ui.p.pic(key(("scene", *th as u8)), || kelp_ui::gfx::decode(a, 4096).map(|mut p| { for q in p.data.chunks_exact_mut(4) { q[3] = 255; } p.crop(560, 110, 290, 185) })), None => self.cover_pic(ui).or_else(|| ui.p.pic(key("sample"), || kelp_ui::gfx::decode(include_bytes!("../../../assets/scenes/cover_low_tide.png"), 400))) } };
            if let Some(p) = pic { ui.p.cover_smooth(&p, x, y, w, 66.0, 12.0); if *th == Theme::Cover { ui.p.round(x, y, w, 66.0, 12.0, SLATE.a(0.45)); } } else { ui.p.round(x, y, w, 66.0, 12.0, SLATE_3); } ui.p.text(x + w / 2.0, y + 82.0, if *th == Theme::Cover { "From the cover" } else { &name }, NOTE.centre().max(w + 8.0), INK); ui.outline(h, x, y, w, 66.0, 12.0); if h.click { pick = Some((*th, file.clone())); }
        }
        if let Some(p) = pick { (self.set.theme, self.set.own_scene) = p; self.prefs.going.clear(); hit = true; } y += 114.0;
        if !self.prefs.done.is_empty() { ui.p.round(X, y, R - X, 42.0, 13.0, FOG); ui.p.text(X + 16.0, y + 21.0, &self.prefs.done.clone(), NOTE.max(R - X - 32.0), INK); y += 54.0; }
        // What a picture of their own can do.
        if let (Theme::Own, Some(s)) = (self.set.theme, self.set.own().cloned()) {
            let mut s = s; let file = s.file.clone(); let mut ch = false; let drifts = [Drift::Fireflies, Drift::Rain, Drift::Snow, Drift::Nothing]; if let Some(n) = row(ui, X, R, y, &format!("In front of {}", kelp_core::short(&s.name, 22)), "It moves with the music.", true, |ui, y| ui.segment(id("drift"), "What moves", &["Fireflies", "Rain", "Snow", "Nothing"], R, y - 23.0, s.drift as usize)) { s.drift = drifts[n]; ch = true; } y += 78.0;
            if let Some(n) = row(ui, X, R, y, "Show the", "The panel is wide, so only a part of a tall picture fits.", true, |ui, y| ui.segment(id("part"), "Part", &["Top", "Middle", "Bottom"], R, y - 23.0, s.part as usize)) { s.part = [Part::Top, Part::Middle, Part::Bottom][n]; ch = true; } y += 78.0;
            if let Some(n) = row(ui, X, R, y, "Draw it as", "Pixels match Pebble and the other scenes.", true, |ui, y| ui.segment(id("photo"), "Draw it as", &["Pixels", "Photo"], R, y - 23.0, s.photo as usize)) { s.photo = n == 1; ch = true; } y += 78.0;
            let sure = self.prefs.going == file; if row(ui, X, R, y, "Remove this picture", if sure { "Kelp deletes its copy. Your own file stays where it is." } else { "From Kelp. Your own file is not touched." }, true, |ui, y| ui.button(id("no scene"), if sure { "Yes, remove it" } else { "Remove" }, R - 136.0, y - 21.0, 136.0, 42.0, if sure { GARIBALDI } else { FOG }, INK, LABEL)) { if sure { if !self.demo { let _ = std::fs::remove_file(sys::home().join("scenes").join(&file)); } self.set.scenes.retain(|o| o.file != file); self.set.theme = Theme::Sunset; self.set.own_scene.clear(); self.prefs.going.clear(); ui.p.forget(key(("own scene", &file))); hit = true; } else { self.prefs.going = file.clone(); } } y += 78.0;
            if ch { if let Some(o) = self.set.scenes.iter_mut().find(|o| o.file == file) { *o = s; } hit = true; }
        }
        if row(ui, X, R, y, "A new scene for every song", "Goes through all of them, your own too. The button in the player skips to the next.", true, |ui, y| ui.toggle(id("per song"), "A new scene for every song", R - 58.0, y - 17.0, self.set.scene_per_song)) { self.set.scene_per_song ^= true; self.isle.tour = None; if self.set.scene_per_song { let s = self.song(); self.next_scene(&s); } hit = true; } y += 78.0;
        let at = !self.set.record as usize; if let Some(n) = row(ui, X, R, y, "Show music as", "The record spins and can be scratched. The cover is just the cover.", true, |ui, y| ui.segment(id("as"), "Show music as", &["Record", "Cover"], R, y - 23.0, at)) { self.set.record = n == 0; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Move with the sound", "Off keeps the picture still and uses less power.", true, |ui, y| ui.toggle(id("react"), "Move with the sound", R - 58.0, y - 17.0, self.set.react_to_sound)) { self.set.react_to_sound ^= true; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Play on when its window is closed", "The X then only hides it. Pause first, or press Alt+F4, to really close it.", true, |ui, y| ui.toggle(id("keep playing"), "Play on when its window is closed", R - 58.0, y - 17.0, self.set.keep_playing)) { self.set.keep_playing ^= true; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Show lyrics", "Asks lrclib.net for the words, using the song title and artist.", true, |ui, y| ui.toggle(id("lyrics"), "Show lyrics", R - 58.0, y - 17.0, self.set.lyrics)) { self.set.lyrics ^= true; hit = true; } y += 78.0; if hit { self.changed(); } y
    }

    /// Copies a picture into Kelp's folder and hangs it behind the music.
    fn add_scene(&mut self, path: &str) {
        let r = match kelp_ui::gfx::decode_file(path, 1900) { None => Err("Windows cannot open that picture. A PNG or JPG always works."), Some(p) if p.w < 64 || p.h < 32 => Err("That picture is too small."), Some(p) => {
            let name = std::path::Path::new(path).file_stem().map(|s| kelp_core::short(&s.to_string_lossy().replace(['_', '-'], " "), 20)).unwrap_or("Mine".into()); let name = { let mut c = name.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }; let file = format!("{:016x}.png", key((path, sys::now()))); let d = sys::home().join("scenes"); let _ = std::fs::create_dir_all(&d);
            if kelp_ui::gfx::save_png(&p, &d.join(&file).to_string_lossy()).is_ok() { Ok(OwnScene { file, name, ..Default::default() }) } else { Err("Windows would not save the picture.") } } };
        match r { Ok(s) => { self.set.theme = Theme::Own; self.set.own_scene = s.file.clone(); self.set.scenes.push(s); self.isle.tour = None; self.prefs.done.clear(); self.changed(); } Err(e) => self.prefs.done = e.into() } host::wake(SETTINGS);
    }

    // ---------------------------------------------------------------- widgets
    fn widgets(&mut self, ui: &mut Ui) -> f32 {
        let mut y = 100.0; let own = self.own_tabs(); let names = self.set.arranged(&own); let shown = self.set.shown(&own); let w = (R - X - 12.0) / 2.0; ui.p.text(X, y, "Switch one off to take it out of the island. Drag the icons in the island to change their order.", NOTE.max(R - X), MOSS); y += 20.0; let (mut flip, mut gone, mut send) = (None, None, None);
        for (i, n) in names.iter().enumerate() {
            let (x, y) = (X + (i % 2) as f32 * (w + 12.0), y + (i / 2) as f32 * 62.0); let o = self.own.iter().find(|o| o.tab() == *n); let (ic, label, note): (&'static Icon, String, String) = match o { Some(o) => (own::face(&o.w), o.w.name.clone(), if o.w.by.is_empty() { "Your widget".into() } else { format!("By {}", o.w.by) }), None => { let t = TABS.iter().position(|t| t == n).unwrap_or(0); (own_face(crate::island::MOVABLE[t]).0, ["Music", "Pouch", "Camera", "Time", "Agents", "Home"][t].into(), ["Player, scenes, volume", "Clipboard and files", "Photos and screenshots", "Focus, timers, stopwatch", "Claude Code and others", "Clock, weather, to do"][t].into()) } };
            let on = shown.contains(n); let only = on && shown.len() == 1; ui.p.round(x, y, w, 54.0, 14.0, FOG); ui.p.round(x + 9.0, y + 9.0, 36.0, 36.0, 11.0, if on { INK } else { INK.a(0.25) }); ui.p.icon(ic, x + 27.0, y + 27.0, 18.0, if on { FOAM } else { FOG }); let room = if o.is_some() { w - 182.0 } else { w - 122.0 }; ui.p.text(x + 56.0, y + 19.0, &label, LABEL.max(room), INK); ui.p.text(x + 56.0, y + 37.0, &note, Style::new(Font::Text, 12.5).max(room), MOSS);
            if let Some(o) = o { let sure = self.prefs.going == *n; if ui.icon_button(key(("send", n)), &icons::EXPORT, &format!("Save {label} as a file"), x + w - 106.0, y + 27.0, 16.0, 28.0, MOSS, false) { send = Some((o.w.id.clone(), o.w.source.clone())); } if ui.icon_button(key(("drop", n)), if sure { &icons::CHECK } else { &icons::TRASH }, &if sure { format!("Yes, delete {label} and what it remembers") } else { format!("Delete {label}") }, x + w - 78.0, y + 27.0, 16.0, 28.0, if sure { Colour::hex(0xB3361A) } else { MOSS }, sure) { gone = Some((n.clone(), o.w.id.clone(), sure)); } }
            if ui.toggle(key(("tab on", n)), &label, x + w - 64.0, y + 10.0, on) && !only { flip = Some((n.clone(), !on)); }
        }
        if let Some((n, on)) = flip { self.show_tab(&n, on); self.prefs.going.clear(); } if let Some((i, s)) = send { own::save_as(i, s); } if let Some((n, i, sure)) = gone { if sure { self.drop_own(&i); self.prefs.going.clear(); } else { self.prefs.going = n; } } y += names.len().div_ceil(2) as f32 * 62.0 + 6.0;
        let usual = self.set.tabs.iter().filter(|t| !t.starts_with("w:")).eq(TABS.iter()) && self.set.hidden.is_empty(); if !usual && ui.button(id("tabs back"), "Put everything back", X, y, 170.0, 38.0, FOG, INK, LABEL) { self.set.hidden.clear(); let mut t = TABS.map(String::from).to_vec(); t.extend(self.set.tabs.iter().filter(|t| t.starts_with("w:")).cloned()); self.set.tabs = t; self.changed(); } if !usual { y += 50.0; }
        if !self.prefs.done.is_empty() { ui.p.round(X, y, R - X, 42.0, 13.0, FOG); ui.p.text(X + 16.0, y + 21.0, &self.prefs.done.clone(), NOTE.max(R - X - 32.0), INK); y += 54.0; }
        y = self.maker(ui, y + 14.0);
        // The library.
        y += 34.0; ui.p.text(X, y, "Library", Style::new(Font::Sign, 26.0), INK); let label = match self.prefs.looking_up { None => "Look for new ones", Some(true) => "Up to date", Some(false) => "Not online yet" }; let lw = ui.p.width(label, LABEL) + 32.0; if ui.button(id("newer"), label, R - lw, y - 19.0, lw, 38.0, FOG, INK, LABEL) && !self.demo { ask::library(&self.bus); } y += 34.0;
        let lib = self.prefs.lib.get_or_insert_with(own::library).clone(); let mut kinds = vec!["All".to_string()]; for w in &lib { if !kinds.contains(&w.kind) { kinds.push(w.kind.clone()); } } let at = self.prefs.kind.min(kinds.len() - 1); let mut x = X;
        for (i, n) in kinds.iter().enumerate() { let w = ui.p.width(n, LABEL) + 26.0; let one = id_n("kind", i as u64); let h = ui.hit_as(one, Role::Radio, n, "", Some(i == at), x, y, w, 34.0); let f = ui.spring(one, 0, (i == at) as u8 as f32, SETTLE); ui.p.round(x, y, w, 34.0, 11.0, FOG.mix(INK, f)); ui.p.text(x + w / 2.0, y + 17.0, n, LABEL.centre(), INK.mix(FOAM, f)); ui.outline(h, x, y, w, 34.0, 11.0); if h.click { self.prefs.kind = i; } x += w + 6.0; } y += 48.0;
        let list: Vec<&Widget> = lib.iter().filter(|w| at == 0 || w.kind == kinds[at]).collect(); let mut add = None; let tall = 178.0; let seen = self.prefs.scroll.map_or(0.0, |s| s.x);
        for (i, g) in list.iter().enumerate() {
            let (x, y) = (X + (i % 2) as f32 * (w + 12.0), y + (i / 2) as f32 * (tall + 12.0)); if y + tall < seen || y > seen + H { continue; } let have = self.own.iter().any(|o| o.w.id == g.id); let over = ui.over(x, y, w, tall); let k = (w - 16.0) / 680.0;
            ui.p.round(x, y, w, tall, 16.0, FOG); ui.p.round(x + 4.0, y + 4.0, w - 8.0, 98.0, 13.0, SLATE); own::sample(ui, g, x + 8.0 + 20.0 * k, y + 13.0, k, over, self.set.pebble); ui.p.text(x + 14.0, y + 120.0, &g.name, LABEL.max(w - 110.0), INK); let hosts = g.hosts(); ui.p.block(x + 14.0, y + 131.0, &g.about, Style::new(Font::Text, 12.0).wrap(w - 108.0, if hosts.is_empty() { 2 } else { 1 }, 16.0), MOSS); if !hosts.is_empty() { ui.p.text(x + 14.0, y + 157.0, &format!("Asks {}", hosts.join(", ")), Style::new(Font::Bold, 11.5).max(w - 108.0), INK); }
            if ui.button(key(("get", &g.id)), if have { "Added" } else { "Add" }, x + w - 84.0, y + 124.0, 72.0, 38.0, if have { FOG.mix(INK, 0.08) } else { INK }, if have { MOSS } else { FOAM }, LABEL) && !have { add = Some((*g).clone()); }
        }
        if let Some(g) = add { let n = g.name.clone(); self.prefs.done = match self.add_own(g) { Ok(()) => format!("{n} is in the island."), Err(e) => e }; } y + list.len().div_ceil(2) as f32 * (tall + 12.0) + 20.0
    }
    /// Ask Claude for a widget, or bring one along.
    fn maker(&mut self, ui: &mut Ui, y: f32) -> f32 {
        let have = self.isle.has(Agent::Claude); let (busy, got) = (self.prefs.make.busy, self.prefs.make.got.is_some()); let h = if got && !self.prefs.make.by_claude { 344.0 } else if got { 408.0 } else { 196.0 } + if self.prefs.make.trouble.is_empty() { 0.0 } else { 24.0 }; ui.p.round(X, y, R - X, h, 20.0, INK); let mut top = y + 30.0;
        if let Some(g) = self.prefs.make.got.clone() {
            ui.p.text(X + 22.0, top, &g.name, Style::new(Font::Sign, 24.0).max(380.0), FOAM); let hosts = g.hosts(); ui.p.text(X + 22.0, top + 24.0, &if hosts.is_empty() { g.about.clone() } else { format!("While it is open it asks {}.", hosts.join(", ")) }, NOTE.max(R - X - 44.0), if hosts.is_empty() { MIST } else { GOLD }); let k = (R - X - 44.0) / 680.0; ui.p.round(X + 22.0, top + 42.0, R - X - 44.0, 196.0 * k + 4.0, 16.0, SLATE); own::sample(ui, &g, X + 22.0 + 20.0 * k, top + 56.0, k, true, self.set.pebble); top += 248.0;
            let new = !self.own.iter().any(|o| o.w.id == g.id); if ui.button(id("keep it"), if new { "Add it to the island" } else { "Replace mine" }, X + 22.0, y + h - 60.0, 170.0, 42.0, GARIBALDI, INK, LABEL) { let n = g.name.clone(); match self.add_own(g) { Ok(()) => { self.prefs.make = Make::default(); self.prefs.done = format!("{n} is in the island."); } Err(e) => self.prefs.make.trouble = e } } if ui.button(id("throw"), "No, thanks", X + 200.0, y + h - 60.0, 110.0, 42.0, FOREST_2, FOAM, LABEL) { self.prefs.make = Make::default(); }
        } else { ui.p.text(X + 22.0, top, "Make your own", Style::new(Font::Sign, 24.0), FOAM); ui.p.text(X + 22.0, top + 25.0, if busy.is_some() { "Claude is drawing it. This takes half a minute or so." } else if have { "Say what it should show. Claude Code on this PC writes it with your own plan." } else { "Ask any chat for one: copy the instructions, then paste its answer here." }, NOTE.max(R - X - 130.0), MIST); if self.set.pebble { let s = if busy.is_some() { &sprites::WORK } else { &sprites::WAVE }; let k = ui.p.crisp(0.8); ui.p.pebble(s, R - 62.0, y + 78.0, k, if ui.still { 0.0 } else { ui.t }); if !ui.still { ui.later(1.0 / 12.0); } } top += 48.0; }
        let trouble = self.prefs.make.trouble.clone();
        if let Some(at) = busy { own::pixels(ui, X + 22.0, top + 12.0, R - X - 44.0, 18.0, 8.0, 1.0 - (-(ui.t - at) / 22.0).exp() as f32, GOLD, FOREST_2, (!ui.still).then_some(ui.t)); if !ui.still { ui.later(1.0 / 30.0); } if ui.button(id("no make"), "Stop waiting", X + 22.0, y + h - 60.0, 128.0, 42.0, FOREST_2, FOAM, LABEL) { self.prefs.make.busy = None; } }
        else if have && (!got || self.prefs.make.by_claude) {
            let mut t = std::mem::take(&mut self.prefs.make.want); let (ch, go, _) = ui.field(id("want"), "What should the widget show?", &mut t, if got { "What should be different?" } else { "The tides in Monterey as pixel waves" }, X + 22.0, top, R - X - 44.0 - 130.0, 44.0, NOTE, true); if ch { self.prefs.make.trouble.clear(); } self.prefs.make.want = t;
            if (ui.button(id("make"), if got { "Change it" } else { "Make it" }, R - 144.0, top, 122.0, 44.0, GOLD, INK, LABEL) || go) && !self.prefs.make.want.trim().is_empty() { let n = self.fresh(); let m = &mut self.prefs.make; m.ticket = n; m.busy = Some(ui.t); m.trouble.clear(); if !self.demo { ask::make(&self.bus, n, m.want.trim().to_string(), m.got.as_ref().map(|g| g.source.clone())); } }
        }
        if !trouble.is_empty() { ui.p.text(X + 22.0, y + h - if got { 76.0 } else { 78.0 }, &trouble, NOTE.max(R - X - 44.0), CORAL); }
        if !got && busy.is_none() { let mut x = X + 22.0; let y = y + h - 58.0; let mut go = None; for (i, n) in ["Open a file", "Paste one", "Copy the instructions"].into_iter().enumerate() { let w = ui.p.width(n, LABEL) + 30.0; if ui.button(id_n("bring", i as u64), n, x, y, w, 38.0, FOREST_2, FOAM, LABEL) { go = Some(i); } x += w + 8.0; }
            if let Some(i) = go.filter(|_| !self.demo) { self.prefs.make.trouble.clear(); match i { 0 => defer(|| { if let Some(p) = sys::pick_file(windows::core::w!("Widgets"), windows::core::w!("*.json;*.txt;*.md")) { let r = own::from_file(&p); with(|k| k.bring(r)); } }), 1 => defer(|| { let r = host::paste_text().ok_or("There is no text to paste.".to_string()).and_then(|t| kelp_core::widget::find(&t)); with(|k| k.bring(r)); }), _ => defer(|| { host::copy_text(&ask::lesson("(write here what it should show)")); with(|k| k.prefs.done = "Copied. Paste it into any chat, say what you want, then copy the answer and choose Paste one.".into()); }) } }
        } y + h
    }
    /// Shows a widget from a file or the clipboard before it goes anywhere.
    pub fn bring(&mut self, r: Result<Widget, String>) { match r { Ok(w) => self.prefs.make = Make { got: Some(w), ..Default::default() }, Err(e) => self.prefs.make.trouble = kelp_core::short(&e, 110) } host::wake(SETTINGS); }

    fn pouch_page(&mut self, ui: &mut Ui) -> f32 {
        let mut y = 104.0; let mut hit = false; if row(ui, X, R, y, "Keep what I copy", "Saved on this PC only, and locked to your Windows account.", false, |ui, y| ui.toggle(id("clip"), "Keep what I copy", R - 58.0, y - 17.0, self.set.clipboard)) { self.set.clipboard ^= true; hit = true; } y += 78.0;
        const DAYS: [u32; 4] = [7, 30, 90, 0]; let at = DAYS.iter().position(|d| *d == self.set.clipboard_days).unwrap_or(1); if let Some(n) = row(ui, X, R, y, "Forget after", "Pinned things stay.", true, |ui, y| ui.segment(id("days"), "Forget after", &["7 days", "30 days", "90 days", "Never"], R, y - 23.0, at)) { self.set.clipboard_days = DAYS[n]; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Photos and screenshots", "Also save them in Pictures, in a folder called Kelp.", true, |ui, y| ui.toggle(id("captures"), "Also save in Pictures", R - 58.0, y - 17.0, self.set.save_captures)) { self.set.save_captures ^= true; hit = true; } y += 78.0;
        if row(ui, X, R, y, "Never copy from", "Password managers are already skipped. Add any other program here.", true, |ui, y| ui.button(id("skip"), "Add a program", R - 136.0, y - 21.0, 136.0, 42.0, FOG, INK, LABEL)) && !self.demo { defer(|| { if let Some(p) = sys::pick_program() { with(|k| { let n = agents::folder_name(&p); if !k.set.clipboard_skip_apps.contains(&n) { k.set.clipboard_skip_apps.push(n); k.changed(); } }); } }); } y += 74.0;
        let mut gone = None; let mut x = X; for (i, a) in self.set.clipboard_skip_apps.iter().enumerate() { let w = ui.p.width(a, NOTE) + 44.0; if x + w > R { x = X; y += 42.0; } ui.p.round(x, y, w, 34.0, 11.0, FOG); ui.p.text(x + 14.0, y + 17.0, a, NOTE, INK); if ui.icon_button(id_n("unskip", i as u64), &icons::X, &format!("Remove {a}"), x + w - 17.0, y + 17.0, 10.0, 24.0, INK, false) { gone = Some(i); } x += w + 8.0; } if let Some(i) = gone { self.set.clipboard_skip_apps.remove(i); hit = true; } if !self.set.clipboard_skip_apps.is_empty() { y += 48.0; }
        let loose = self.pouch.items.iter().filter(|i| !i.pinned).count(); let sure = self.prefs.sure; let note = if sure { format!("This removes {loose} things for good. Your files themselves are not touched.") } else { format!("{} things in the Pouch, {} of them pinned.", self.pouch.items.len(), self.pouch.items.len() - loose) }; if row(ui, X, R, y, "Empty the Pouch", &note, true, |ui, y| ui.button(id("clear"), if sure { "Yes, empty it" } else { "Empty it" }, R - 136.0, y - 21.0, 136.0, 42.0, if sure { GARIBALDI } else { FOG }, INK, LABEL)) { if sure { self.clear_pouch(kelp_core::pouch::Filter::All, ""); self.pouch.forget(); self.prefs.sure = false; } else if loose > 0 { self.prefs.sure = true; } } y += 78.0; if hit { self.changed(); } y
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
        if row(ui, X, R, y, "Show what is left of each plan", "Kelp asks claude and codex on this PC while the Agents tab is open.", true, |ui, y| ui.toggle(id("quota"), "Show what is left", R - 58.0, y - 17.0, self.set.show_quota)) { self.set.show_quota ^= true; if !self.set.show_quota { self.quota.clear(); self.isle.meters = false; } self.changed(); } y += 92.0;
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
        ui.p.block(X, y, "Kelp has no account, no tracking and no server. It goes online only for lyrics, weather and widgets that say so, and only after you turn those on.", NOTE.wrap(R - X, 2, 21.0), MOSS); ui.p.text(X, y + 62.0, concat!("Version ", env!("CARGO_PKG_VERSION")), NOTE, MOSS); if hit { self.changed(); } y + 90.0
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
