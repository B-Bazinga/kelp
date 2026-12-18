//! Immediate-mode widgets. Each one draws itself, reports what happened, and leaves a note for screen readers.
use crate::{gfx::{key, Font, Painter, Style}, icons::{self, Icon}, theme::*};
use kelp_core::spring::{Feel, Spring, NUDGE, SETTLE, SURFACE};
use std::collections::HashMap;

pub type Id = u64;
pub fn id(s: &str) -> Id { key(s) }
pub fn id_n(s: &str, n: u64) -> Id { key((s, n)) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key { Enter, Space, Escape, Tab, BackTab, Left, Right, Up, Down, Home, End, PageUp, PageDown, Backspace, Delete, Ctrl(char) }

#[derive(Default, Clone)]
pub struct Input {
    pub mouse: Option<(f32, f32)>, pub down: bool, pub pressed: bool, pub released: bool, pub right: bool, pub double: bool, pub shift: bool,
    pub wheel: f32, pub keys: Vec<Key>, pub text: String,
}
impl Input {
    /// Forgets what only lasts one frame.
    pub fn next(&mut self) { self.pressed = false; self.released = false; self.right = false; self.double = false; self.wheel = 0.0; self.keys.clear(); self.text.clear(); }
    pub fn key(&self, k: Key) -> bool { self.keys.contains(&k) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role { Button, Switch, Slider, Field, Tab, Text, Radio, Check }
#[derive(Clone, Debug, PartialEq)]
pub struct Node { pub id: Id, pub role: Role, pub label: String, pub value: String, pub on: Option<bool>, pub rect: (f32, f32, f32, f32) }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Cursor { #[default] Arrow, Hand, Text, Grab, Cross }

#[derive(Default)]
struct Edit { caret: usize, mark: usize, scroll: f32, blink: f64 }
#[derive(Default)]
pub struct Memory {
    springs: HashMap<(Id, u8), (Spring, u32)>, edits: HashMap<Id, Edit>, frame: u32,
    pub focus: Option<Id>, pub ring: bool, active: Option<Id>, from: (f32, f32), order: Vec<Id>,
    pub nodes: Vec<Node>,
    /// Presses that came from a screen reader or another assistive tool.
    pub clicks: Vec<Id>,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Hit { pub hover: bool, pub down: bool, pub pressed: bool, pub click: bool, /** The button came up after a press here, wherever the pointer is by now. */ pub let_go: bool, pub focus: bool, pub right: bool, pub double: bool, pub drag: Option<(f32, f32)>, pub at: (f32, f32) }

pub struct Ui<'a> {
    pub p: &'a mut Painter, pub i: &'a mut Input, pub m: &'a mut Memory,
    pub dt: f32, pub t: f64,
    /// Off for anything fading away: it still draws but cannot be used.
    pub live: bool,
    /// No movement, for people who ask for that.
    pub still: bool,
    pub cursor: Cursor, pub moving: bool, pub wake: Option<f32>, /** Where the window should be from this frame on, in screen pixels. */ pub origin: Option<(i32, i32)>, hits: Option<(f32, f32, f32, f32)>,
}

pub const BODY: Style = Style::new(Font::Text, 13.0);
pub const STRONG: Style = Style::new(Font::Bold, 13.0);

impl<'a> Ui<'a> {
    pub fn new(p: &'a mut Painter, i: &'a mut Input, m: &'a mut Memory, dt: f32, t: f64, still: bool) -> Self { m.order.clear(); m.nodes.clear(); m.frame += 1; Ui { p, i, m, dt, t, live: true, still, cursor: Cursor::Arrow, moving: false, wake: None, origin: None, hits: None } }
    /// Draw again as soon as possible.
    pub fn animate(&mut self) { self.moving = true; }
    /// Draw again in `s` seconds, for slow things.
    pub fn later(&mut self, s: f32) { self.wake = Some(self.wake.map_or(s, |w| w.min(s))); }
    pub fn finish(&mut self) {
        if self.i.pressed && self.m.active.is_none() { self.m.focus = None; }
        if !self.i.down { self.m.active = None; }
        let n = self.m.order.len() as i32;
        let d = if self.i.key(Key::Tab) { 1 } else if self.i.key(Key::BackTab) { -1 } else { 0 };
        if d != 0 && n > 0 {
            let at = self.m.focus.and_then(|f| self.m.order.iter().position(|o| *o == f)).map_or(if d > 0 { -1 } else { 0 }, |i| i as i32);
            self.m.focus = Some(self.m.order[(at + d).rem_euclid(n) as usize]); self.m.ring = true; self.moving = true;
        }
        self.m.clicks.clear();
        if self.m.frame % 600 == 0 { let f = self.m.frame; self.m.springs.retain(|_, (s, u)| f - *u < 600 || !s.still()); }
    }

    /// A spring that belongs to a widget.
    pub fn spring(&mut self, id: Id, slot: u8, to: f32, feel: Feel) -> f32 {
        let f = self.m.frame; let (s, used) = self.m.springs.entry((id, slot)).or_insert((Spring::new(to, feel), f)); *used = f;
        if self.still { s.jump(to); } else { s.aim_with(to, feel).step(self.dt); if !s.still() { self.moving = true; } }
        s.x
    }
    pub fn kick(&mut self, id: Id, slot: u8, v: f32) { if let Some((s, _)) = self.m.springs.get_mut(&(id, slot)) { s.v += v; } }
    pub fn jump(&mut self, id: Id, slot: u8, x: f32, feel: Feel) { let f = self.m.frame; self.m.springs.insert((id, slot), (Spring::new(x, feel), f)); }

    /// Limits where clicks count, in current coordinates. For scrolling areas.
    pub fn hits_in(&mut self, r: Option<(f32, f32, f32, f32)>) { self.hits = r.map(|r| self.boxed(r.0, r.1, r.2, r.3)); }
    fn boxed(&self, x: f32, y: f32, w: f32, h: f32) -> (f32, f32, f32, f32) { let (a, b) = (self.p.place(x, y), self.p.place(x + w, y + h)); (a.0, a.1, b.0 - a.0, b.1 - a.1) }
    pub fn over(&self, x: f32, y: f32, w: f32, h: f32) -> bool { let r = self.boxed(x, y, w, h); let inside = |r: (f32, f32, f32, f32), m: (f32, f32)| m.0 >= r.0 && m.1 >= r.1 && m.0 < r.0 + r.2 && m.1 < r.1 + r.3; self.live && self.i.mouse.is_some_and(|m| inside(r, m) && self.hits.is_none_or(|h| inside(h, m))) }
    /// Makes an area clickable, reachable by keyboard and known to screen readers.
    pub fn hit(&mut self, id: Id, role: Role, label: &str, x: f32, y: f32, w: f32, h: f32) -> Hit { self.hit_as(id, role, label, "", None, x, y, w, h) }
    pub fn hit_as(&mut self, id: Id, role: Role, label: &str, value: &str, on: Option<bool>, x: f32, y: f32, w: f32, h: f32) -> Hit {
        if !self.live { return Hit::default(); }
        let rect = self.boxed(x, y, w, h); let hover = self.over(x, y, w, h); let mouse = self.i.mouse.unwrap_or((-1e4, -1e4));
        self.m.order.push(id); self.m.nodes.push(Node { id, role, label: label.into(), value: value.into(), on, rect });
        let mut r = Hit { hover, at: (mouse.0 - rect.0, mouse.1 - rect.1), right: hover && self.i.right, double: hover && self.i.double, ..Default::default() };
        if hover && self.i.pressed && self.m.active.is_none() { self.m.active = Some(id); self.m.focus = Some(id); self.m.ring = false; self.m.from = mouse; r.pressed = true; }
        if self.m.active == Some(id) {
            if self.i.down { r.down = true; r.drag = Some((mouse.0 - self.m.from.0, mouse.1 - self.m.from.1)); }
            if self.i.released { r.click = hover; r.let_go = true; self.m.active = None; }
        }
        r.focus = self.m.focus == Some(id);
        if r.focus && role != Role::Field && (self.i.key(Key::Enter) || self.i.key(Key::Space)) { r.click = true; }
        if self.m.clicks.contains(&id) { r.click = true; }
        if hover { self.cursor = if role == Role::Field { Cursor::Text } else { Cursor::Hand }; }
        r
    }
    /// Like `hit`, for something large with smaller controls lying on top. A press on one of those `holes` is left for them.
    pub fn hit_around(&mut self, id: Id, role: Role, label: &str, r: (f32, f32, f32, f32), holes: &[(f32, f32, f32, f32)]) -> Hit {
        let on = holes.iter().any(|h| self.over(h.0, h.1, h.2, h.3)); let (p, d) = (self.i.pressed, self.i.double); if on { self.i.pressed = false; self.i.double = false; }
        let h = self.hit(id, role, label, r.0, r.1, r.2, r.3); self.i.pressed = p; self.i.double = d; h
    }
    /// Gives the last widget a clearer name for screen readers than the text drawn on it.
    pub fn named(&mut self, s: &str) { if let Some(n) = self.m.nodes.last_mut().filter(|_| self.live) { n.label = s.into(); } }
    /// The outline that shows keyboard users where they are.
    pub fn outline(&mut self, r: Hit, x: f32, y: f32, w: f32, h: f32, round: f32) { if r.focus && self.m.ring { self.p.round_line(x - 3.0, y - 3.0, w + 6.0, h + 6.0, round + 3.0, 2.0, GOLD); } }

    /// A plain filled button. Grows back with a small bounce when let go.
    pub fn button(&mut self, id: Id, label: &str, x: f32, y: f32, w: f32, h: f32, bg: Colour, fg: Colour, s: Style) -> bool {
        let r = self.hit(id, Role::Button, label, x, y, w, h);
        let (k, hov) = (self.spring(id, 0, if r.down { 0.95 } else { 1.0 }, NUDGE), self.spring(id, 1, r.hover as u8 as f32, SETTLE));
        self.p.save(); self.p.zoom_at(x + w / 2.0, y + h / 2.0, k);
        self.p.round(x, y, w, h, (h * 0.32).min(16.0), bg.mix(if bg.luma() > 0.4 { Colour::hex(0xFFFFFF) } else { FOG }, 0.1 * hov));
        self.p.text(x + w / 2.0, y + h / 2.0, label, s.centre().max(w - 12.0), fg); self.outline(r, x, y, w, h, (h * 0.32).min(16.0)); self.p.restore();
        r.click
    }
    /// An icon with a soft square behind it on hover.
    pub fn icon_button(&mut self, id: Id, icon: &'static Icon, label: &str, cx: f32, cy: f32, size: f32, around: f32, c: Colour, on: bool) -> bool {
        let (x, y) = (cx - around / 2.0, cy - around / 2.0); let r = self.hit(id, Role::Button, label, x, y, around, around);
        let (k, hov) = (self.spring(id, 0, if r.down { 0.84 } else { 1.0 }, NUDGE), self.spring(id, 1, r.hover as u8 as f32, SETTLE));
        self.p.save(); self.p.zoom_at(cx, cy, k); self.p.round(x, y, around, around, around * 0.33, if c.luma() > 0.3 { FOG.a(0.12 * hov + if on { 0.12 } else { 0.0 }) } else { INK.a(0.08 * hov) });
        self.p.icon(icon, cx, cy, size, c.mix(if c.luma() > 0.3 { FOAM } else { INK }, hov)); self.outline(r, x, y, around, around, around * 0.33); self.p.restore();
        r.click
    }
    /// 58 by 34, as in the settings design.
    pub fn toggle(&mut self, id: Id, label: &str, x: f32, y: f32, on: bool) -> bool {
        let r = self.hit_as(id, Role::Switch, label, "", Some(on), x, y, 58.0, 34.0);
        let (k, press) = (self.spring(id, 0, on as u8 as f32, SURFACE), self.spring(id, 1, r.down as u8 as f32, NUDGE));
        self.p.round(x, y, 58.0, 34.0, 17.0, MOSS.mix(INK, k.clamp(0.0, 1.0)));
        let w = 26.0 + press * 5.0; let left = x + 4.0 + k * (50.0 - w); self.p.round(left, y + 4.0, w, 26.0, 13.0, FOAM.mix(GOLD, k.clamp(0.0, 1.0)));
        self.outline(r, x, y, 58.0, 34.0, 17.0); r.click
    }
    /// A row of choices that ends at `right`. Returns the new choice. An `at` past the end means none of them.
    pub fn segment(&mut self, id: Id, label: &str, names: &[&str], right: f32, y: f32, at: usize) -> Option<usize> {
        let s = Style::new(Font::Bold, 14.0); let ws: Vec<f32> = names.iter().map(|n| self.p.width(n, s) + 30.0).collect(); let total: f32 = ws.iter().sum::<f32>() + 8.0;
        let x = right - total; self.p.round(x, y, total, 46.0, 14.0, FOG); let mut out = None;
        let (tx, tw) = (self.spring(id, 0, x + 4.0 + ws.iter().take(at).sum::<f32>(), SURFACE), self.spring(id, 1, ws.get(at).copied().unwrap_or(0.0), SURFACE)); if tw > 1.0 { self.p.round(tx, y + 4.0, tw, 38.0, 11.0, INK); }
        let mut l = x + 4.0;
        for (i, n) in names.iter().enumerate() {
            let one = key((id, i)); let r = self.hit_as(one, Role::Radio, &format!("{label}: {n}"), "", Some(i == at), l, y + 4.0, ws[i], 38.0); if r.click && i != at { out = Some(i); }
            let c = self.spring(one, 2, (i == at) as u8 as f32, SETTLE); self.p.text(l + ws[i] / 2.0, y + 23.0, n, s.centre(), INK.mix(FOAM, c)); self.outline(r, l, y + 4.0, ws[i], 38.0, 11.0); l += ws[i];
        }
        out
    }

    /// One line of text to type in. Returns (changed, pressed Enter, has focus).
    pub fn field(&mut self, id: Id, label: &str, text: &mut String, hint: &str, x: f32, y: f32, w: f32, h: f32, s: Style, dark: bool) -> (bool, bool, bool) {
        let r = self.hit_as(id, Role::Field, label, text, None, x, y, w, h); let focus = r.focus && self.live; let before = text.clone(); let mut submit = false;
        let mut e = self.m.edits.remove(&id).unwrap_or_default(); let n = text.chars().count(); e.caret = e.caret.min(n); e.mark = e.mark.min(n);
        let at = |t: &str, c: usize| t.char_indices().nth(c).map_or(t.len(), |x| x.0);
        if focus {
            if r.pressed || r.drag.is_some_and(|_| self.i.down) {
                let mx = r.at.0 - 12.0 + e.scroll; let mut best = (f32::MAX, 0); for c in 0..=n { let d = (self.caret(text, c, s) - mx).abs(); if d < best.0 { best = (d, c); } } e.caret = best.1; if r.pressed { e.mark = e.caret; } e.blink = self.t;
            }
            if r.double { e.mark = 0; e.caret = n; }
            let cut = |t: &mut String, e: &mut Edit| -> bool { let (a, b) = (e.caret.min(e.mark), e.caret.max(e.mark)); if a == b { return false; } t.replace_range(at(t, a)..at(t, b), ""); e.caret = a; e.mark = a; true };
            for k in self.i.keys.clone() {
                let len = text.chars().count(); let keep = self.i.shift; let go = |e: &mut Edit, c: usize| { e.caret = c; if !keep { e.mark = c; } }; e.blink = self.t;
                match k {
                    Key::Left => { let c = if e.caret != e.mark && !keep { e.caret.min(e.mark) } else { e.caret.saturating_sub(1) }; go(&mut e, c) }
                    Key::Right => { let c = if e.caret != e.mark && !keep { e.caret.max(e.mark) } else { (e.caret + 1).min(len) }; go(&mut e, c) }
                    Key::Home => go(&mut e, 0), Key::End => go(&mut e, len),
                    Key::Backspace => if !cut(text, &mut e) && e.caret > 0 { text.remove(at(text, e.caret - 1)); e.caret -= 1; e.mark = e.caret; },
                    Key::Delete => if !cut(text, &mut e) && e.caret < len { text.remove(at(text, e.caret)); },
                    Key::Ctrl('A') => { e.mark = 0; e.caret = len; }
                    Key::Ctrl(c @ ('C' | 'X')) => { let (a, b) = (e.caret.min(e.mark), e.caret.max(e.mark)); if a < b { crate::host::copy_text(&text[at(text, a)..at(text, b)]); if c == 'X' { cut(text, &mut e); } } }
                    Key::Ctrl('V') => if let Some(t) = crate::host::paste_text() { cut(text, &mut e); let t: String = t.chars().map(|c| if c.is_control() { ' ' } else { c }).take(2000).collect(); text.insert_str(at(text, e.caret), &t); e.caret += t.chars().count(); e.mark = e.caret; },
                    Key::Enter => submit = true,
                    _ => {}
                }
            }
            if !self.i.text.is_empty() { cut(text, &mut e); text.insert_str(at(text, e.caret), &self.i.text); e.caret += self.i.text.chars().count(); e.mark = e.caret; e.blink = self.t; }
            // Keys typed here belong here.
            self.i.text.clear(); self.i.keys.retain(|k| matches!(k, Key::Escape | Key::Tab | Key::BackTab));
        }
        let (bg, fg, dim) = if dark { (SLATE_3, FOAM, MIST) } else { (FOG, INK, MOSS) };
        let on = self.spring(id, 1, focus as u8 as f32, SETTLE); self.p.round(x, y, w, h, 11.0, bg); if on > 0.01 { self.p.round_line(x, y, w, h, 11.0, 1.8, GOLD.a(on)); }
        let cx = self.caret(text, e.caret, s); let room = w - 24.0; if cx - e.scroll > room { e.scroll = cx - room; } if cx < e.scroll { e.scroll = cx; } if !focus { e.scroll = 0.0; }
        self.p.save(); self.p.clip(x + 10.0, y, w - 20.0, h);
        if focus && e.caret != e.mark { let a = self.caret(text, e.mark, s); self.p.round(x + 12.0 - e.scroll + a.min(cx), y + h / 2.0 - s.size * 0.8, (a - cx).abs(), s.size * 1.6, 3.0, GOLD.a(0.35)); }
        if text.is_empty() { self.p.text(x + 12.0, y + h / 2.0, hint, s, dim); } else { self.p.text(x + 12.0 - e.scroll, y + h / 2.0, text, s, fg); }
        if focus { if ((self.t - e.blink) * 1.8) as i64 % 2 == 0 { self.p.rect(x + 12.0 - e.scroll + cx, y + h / 2.0 - s.size * 0.7, 1.6, s.size * 1.4, fg); } self.later(0.1); }
        self.p.restore(); self.m.edits.insert(id, e);
        (*text != before, submit, focus)
    }
    fn caret(&mut self, t: &str, n: usize, s: Style) -> f32 { let head: String = t.chars().take(n).collect(); if head.is_empty() { 0.0 } else { self.p.width(&head, s) } }
    pub fn focus(&mut self, id: Id) { self.m.focus = Some(id); self.moving = true; }

    /// A tick box with a label on slate.
    pub fn tick(&mut self, id: Id, x: f32, y: f32, on: bool) { let k = self.spring(id, 3, on as u8 as f32, SURFACE); let c = k.clamp(0.0, 1.0); self.p.save(); self.p.zoom_at(x, y, 1.0 + 0.08 * k); self.p.round(x - 10.0, y - 10.0, 20.0, 20.0, 7.0, MINT.a(c)); if c < 1.0 { self.p.round_line(x - 9.0, y - 9.0, 18.0, 18.0, 6.0, 2.0, MIST.a(1.0 - c)); } if k > 0.05 { self.p.icon(&icons::CHECK, x, y, 13.0 * k.max(0.0), INK); } self.p.restore(); }
}
