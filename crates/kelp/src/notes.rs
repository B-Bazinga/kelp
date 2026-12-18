//! Notifications: one at a time in the pill, and a list of the last ones behind the bell.
use crate::{app::{Kelp, Notice}, island::{Pose, OPEN_H, TAB_NOTES}, panels::brand, sys};
use kelp_core::{agents::Agent, ago, spring::{NUDGE, SETTLE}};
use kelp_ui::{host, icons::{self, Icon}, sprites, theme::*, ui::{id, id_n, Role, BODY, STRONG}, Font, Style, Ui};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum From { Timer, Agent(Agent), Battery, Capture, Copy, Song, /** A closed player that plays on. */ Keep, Kelp }
pub struct Note { id: u64, from: From, title: String, detail: String, at: i64, tab: usize, good: bool }
/// Older ones are forgotten. Nothing is written to disk.
const MOST: usize = 40;
impl From { pub fn icon(self, good: bool) -> &'static Icon { match self { From::Timer => &icons::TIMER, From::Agent(a) => brand(a), From::Battery => if good { &icons::BATTERY_CHARGING } else { &icons::BATTERY_HIGH }, From::Capture => &icons::CAMERA, From::Copy => &icons::TOTE, From::Song | From::Keep => &icons::MUSIC_NOTES, From::Kelp => &icons::WARNING } } }

impl Kelp {
    fn wants(&self, f: From) -> bool { let s = &self.set; match f { From::Timer => s.notify_timers, From::Agent(_) => s.notify_agents, From::Battery => s.notify_battery, From::Copy => s.notify_copies, From::Song => s.notify_songs, From::Capture | From::Keep | From::Kelp => true } }
    /// Puts something in the list. Returns false when the person turned this kind off.
    pub fn note(&mut self, from: From, title: &str, detail: &str, good: bool, tab: usize) -> bool { if !self.wants(from) { return false; } let id = self.fresh(); self.notes.insert(0, Note { id, from, title: title.into(), detail: detail.into(), at: sys::now(), tab, good }); self.notes.truncate(MOST); if !(self.isle.open && self.isle.tab == TAB_NOTES) { self.unread += 1; } true }
    /// Lists it, and shows it in the pill unless that would be in the way.
    pub fn notify(&mut self, from: From, title: impl Into<String>, detail: impl Into<String>, pose: Pose, good: bool, tab: usize) {
        let (title, detail) = (title.into(), detail.into()); if !self.note(from, &title, &detail, good, tab) { return; } host::wake(crate::app::ISLAND); if self.set.quiet || self.isle.open { return; }
        let secs = self.set.notify_secs.clamp(2, 30) as f64; let n = Notice { text: title, detail, icon: from.icon(good), pose, until: host::time() + secs, secs, tab, good, alarm: false }; if self.notice.is_some() { if self.queue.len() < 6 { self.queue.push_back(n); } } else { self.notice = Some(n); }
    }
    pub fn trouble(&mut self, what: &str) { self.notify(From::Kelp, what, "", Pose::Idle, false, TAB_NOTES); }
    /// The next one follows once the last has had its time.
    pub fn next_notice(&mut self, t: f64) { if self.notice.as_ref().is_some_and(|n| n.until <= t) { self.notice = None; } if self.notice.is_none() { if let Some(mut n) = self.queue.pop_front() { n.until = t + n.secs; self.notice = Some(n); } } }
    pub fn dismiss(&mut self) { self.notice = None; let t = host::time(); self.next_notice(t); host::wake(crate::app::ISLAND); }

    pub fn notes_panel(&mut self, ui: &mut Ui) {
        self.unread = 0; ui.p.text(20.0, 63.0, "Notifications", Style::new(Font::Sign, 21.0), FOAM); let q = self.set.quiet; let label = if q { "Quiet is on" } else { "Quiet" }; let w = ui.p.width(label, STRONG) + 44.0; let mut x = 660.0;
        if !self.notes.is_empty() { x -= 82.0; if ui.button(id("sweep"), "Clear all", x, 48.0, 82.0, 30.0, SLATE_3, FOAM, STRONG) { self.notes.clear(); self.isle.note_at = 0; } x -= 8.0; }
        x -= w; let one = id("quiet"); let h = ui.hit_as(one, Role::Switch, "Quiet. New notifications are only listed here", "", Some(q), x, 48.0, w, 30.0); let on = ui.spring(one, 0, q as u8 as f32, SETTLE); let hov = ui.spring(one, 1, h.hover as u8 as f32, NUDGE); ui.p.round(x, 48.0, w, 30.0, 10.0, SLATE_3.mix(FOG, 0.1 * hov).mix(GOLD, on)); let c = FOAM.mix(INK, on); ui.p.icon(if q { &icons::BELL_SLASH } else { &icons::BELL }, x + 18.0, 63.0, 14.0, c); ui.p.text(x + 32.0, 63.0, label, STRONG, c); ui.outline(h, x, 48.0, w, 30.0, 10.0); if h.click { self.set.quiet = !q; self.changed(); }
        if self.notes.is_empty() {
            if self.set.pebble { let (s, t, _) = self.act(ui, "notes", None, &sprites::NAP, 0); let size = ui.p.crisp(0.8); ui.p.pebble(s, 120.0, OPEN_H - 4.0, size, t); } else { ui.p.icon(&icons::BELL, 120.0, 156.0, 56.0, SLATE_3); }
            ui.p.text(214.0, 138.0, "All quiet", Style::new(Font::Sign, 22.0), FOAM); ui.p.block(214.0, 152.0, "Timers, agents, the battery and new pictures tell you here. You choose which in Settings.", BODY.wrap(380.0, 2, 19.0), MIST); return;
        }
        const ROWS: usize = 3; let most = self.notes.len().saturating_sub(ROWS); if ui.over(0.0, 84.0, 680.0, 152.0) && ui.i.wheel != 0.0 { self.isle.note_at = (self.isle.note_at as i32 - ui.i.wheel.signum() as i32).clamp(0, most as i32) as usize; } self.isle.note_at = self.isle.note_at.min(most); let now = sys::now(); let (mut gone, mut go) = (None, None); ui.later(30.0);
        for (i, n) in self.notes.iter().enumerate().skip(self.isle.note_at).take(ROWS) {
            let y = 88.0 + (i - self.isle.note_at) as f32 * 46.0; let one = id_n("note", n.id); let h = ui.hit(one, Role::Button, &format!("{}. {}", n.title, n.detail), 20.0, y, 600.0, 42.0); let over = ui.over(20.0, y, 640.0, 42.0); let f = ui.spring(one, 0, over as u8 as f32, SETTLE); ui.p.round(20.0, y, 640.0, 42.0, 13.0, SLATE_2.mix(SLATE_3, f));
            ui.p.round(27.0, y + 7.0, 28.0, 28.0, 9.0, if n.good { SLATE_3.mix(SLATE, f * 0.4) } else { CORAL.a(0.2) }); ui.p.icon(n.from.icon(n.good), 41.0, y + 21.0, 15.0, if n.good { GOLD } else { CORAL }); let when = match now - n.at { d if d < 60_000 => "now".to_string(), d => format!("{} ago", ago(d)) }; let tw = ui.p.text(if over { 622.0 } else { 646.0 }, y + 21.0, &when, Style::new(Font::Text, 12.0).right(), MIST); let room = 560.0 - tw;
            if n.detail.is_empty() { ui.p.text(66.0, y + 21.0, &n.title, STRONG.max(room), FOAM); } else { let w = ui.p.text(66.0, y + 21.0, &n.title, STRONG.max(room), FOAM); if room - w > 60.0 { ui.p.text(76.0 + w, y + 21.0, &n.detail, BODY.max(room - w - 14.0), MIST); } } ui.outline(h, 20.0, y, 640.0, 42.0, 13.0);
            if over && ui.icon_button(id_n("unnote", n.id), &icons::X, "Remove", 642.0, y + 21.0, 11.0, 26.0, MIST, false) { gone = Some(i); } else if h.click { go = Some(n.tab); }
        }
        if most > 0 { let t = 134.0 * ROWS as f32 / self.notes.len() as f32; ui.p.round(667.0, 88.0 + (134.0 - t) * self.isle.note_at as f32 / most as f32, 3.0, t, 1.5, FOG.a(0.3)); }
        if let Some(i) = gone { self.notes.remove(i); } if let Some(t) = go.filter(|t| *t != TAB_NOTES) { self.isle.turn(t); }
    }
}
