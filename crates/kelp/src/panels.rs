//! The open island: a bar of tabs and five panels, 680 by 236.
use kelp_core::settings::Theme;
use crate::{acp, app::{Kelp, Todo}, clip, cam::Cam, island::{Haul, MOVABLE, OPEN_H, TABS, TAB_AGENTS, TAB_HOME, TAB_NOTES, TAB_POUCH, TAB_SHOT, TAB_TIME}, media::{Do, Voice}, net, prefs, snip, sys};
use kelp_core::{agents::{Agent, Session, State}, ago, clock, lyrics, pouch::{Filter, Item, Kind as What, FILTERS}, short, spring::{clamp01, NUDGE, SETTLE, SURFACE}, timers::Kind};
use kelp_ui::{gfx::key, host::defer, icons::{self, Icon}, record::{SLIDE, SPEED}, sprites, stage::GROUND, theme::*, ui::{id, id_n, Cursor, Role, BODY, STRONG}, Font, Key, Style, Ui};

const SMALL: Style = Style::new(Font::Text, 12.0);
const DIGITS: Style = Style::new(Font::Time, 10.5);
const MONO: Style = Style::new(Font::Time, 11.5);
pub fn brand(a: Agent) -> &'static Icon { match a { Agent::Claude => &icons::CLAUDE, Agent::Codex => &icons::OPENAI, Agent::Gemini => &icons::GOOGLEGEMINI, _ => &icons::TERMINAL_WINDOW } }

pub fn open(k: &mut Kelp, ui: &mut Ui, b: &[f32]) {
    let all = ui.live;
    for i in 0..TABS {
        let a = k.isle.tabs_at(i); if a.0 < 0.01 { continue; } ui.live = all && k.isle.tab == i && a.0 > 0.5; ui.p.save(); ui.p.translate(a.1, 0.0); ui.p.fade(a.0);
        match i { 0 => now(k, ui, b), TAB_POUCH => pouch(k, ui), TAB_TIME => time(k, ui), TAB_AGENTS => agents(k, ui), TAB_HOME => home(k, ui), TAB_SHOT => shot(k, ui), _ => k.notes_panel(ui) } ui.p.restore();
    }
    ui.live = all; bar(k, ui);
}

fn bar(k: &mut Kelp, ui: &mut Ui) {
    let face = |t: usize| -> (&'static Icon, &str) { match t { 0 => (&icons::MUSIC_NOTES, "Now"), TAB_POUCH => (&icons::TOTE, "Pouch"), TAB_SHOT => (&icons::CAMERA, "Camera and screenshots"), TAB_TIME => (&icons::TIMER, "Time"), TAB_AGENTS => (&icons::TERMINAL_WINDOW, "Agents"), _ => (&icons::SQUARES_FOUR, "Home") } };
    // Taking hold of a tab and dragging it gives it another place. The others step aside while it is still in the hand.
    let left = |n: usize| 20.0 + n as f32 * 44.0; let last_seat = left(TABS - 2); let mut seen = [(0, 0.0, 0.0, 0.0, kelp_ui::ui::Hit::default()); TABS - 1]; let mut held = false;
    for (n, t) in k.isle.order.into_iter().enumerate() {
        let (_, label) = face(t); let one = id_n("tab", t as u64); let hauled = k.isle.haul.as_ref().is_some_and(|h| h.tab == t); let mut x = if hauled { ui.spring(one, 2, left(n), SURFACE) } else { ui.spring(one, 2, left(n), SETTLE) };
        let r = ui.hit_as(one, Role::Tab, label, "", Some(t == k.isle.tab), x, 6.0, 40.0, 32.0);
        if let Some((dx, _)) = r.drag { if dx.abs() > 6.0 && k.isle.haul.is_none() { k.isle.haul = Some(Haul { tab: t, from: x, moved: false }); k.isle.leaving = None; } }
        if let (Some((dx, _)), Some(h)) = (r.drag, k.isle.haul.as_ref().filter(|h| h.tab == t)) {
            held = true; x = (h.from + dx).clamp(left(0) - 6.0, last_seat + 6.0); ui.jump(one, 2, x, SURFACE); let to = (((x - 20.0) / 44.0).round().max(0.0) as usize).min(TABS - 2); if k.isle.reseat(t, to) { if let Some(h) = &mut k.isle.haul { h.moved = true; } ui.animate(); }
        }
        if r.click && k.isle.haul.is_none() { k.isle.turn(t); ui.animate(); }
        if r.focus && ui.i.shift { let to = if ui.i.key(kelp_ui::ui::Key::Left) { n.checked_sub(1) } else if ui.i.key(kelp_ui::ui::Key::Right) { Some(n + 1) } else { None }; if let Some(to) = to { if k.isle.reseat(t, to) { k.isle.haul = Some(Haul { tab: t, from: x, moved: true }); ui.animate(); } } }
        let on = ui.spring(one, 0, (t == k.isle.tab || r.hover) as u8 as f32, SETTLE); let s = ui.spring(one, 1, if hauled && r.down { 1.16 } else if r.down { 0.86 } else { 1.0 }, NUDGE); seen[n] = (t, x, on, s, r);
    }
    if !held { k.drop_tab(); }
    let i = id("tabs"); let here = ui.spring(i, 2, (k.isle.tab != TAB_NOTES) as u8 as f32, SETTLE); let lifted = k.isle.haul.as_ref().map(|h| h.tab);
    if let Some(x) = seen.iter().find(|s| s.0 == k.isle.tab && lifted == Some(s.0)).map(|s| s.1) { ui.jump(i, 0, x, SURFACE); ui.jump(i, 1, x, SETTLE); }
    let to = if lifted == Some(k.isle.tab) { seen.iter().find(|s| s.0 == k.isle.tab).map_or(20.0, |s| s.1) } else { left(k.isle.seat(if k.isle.tab == TAB_NOTES { MOVABLE[TABS - 2] } else { k.isle.tab })) };
    let was = ui.spring(i, 0, to, SURFACE); let last = ui.spring(i, 1, to, SETTLE); let grow = (was - last).abs().min(14.0); ui.p.round(was - grow / 2.0, 6.0, 40.0 + grow, 32.0, 11.0, SLATE_3.a(here));
    // The one in the hand is drawn last, above the others.
    for up in [false, true] { for &(t, x, on, s, r) in seen.iter().filter(|s| (lifted == Some(s.0)) == up) { if up && t != k.isle.tab { ui.p.round(x, 6.0, 40.0, 32.0, 11.0, SLATE_3); } ui.p.icon(face(t).0, x + 20.0, 22.0, 17.0 * s, MIST.mix(FOAM, if up { 1.0 } else { on })); ui.outline(r, x, 6.0, 40.0, 32.0, 11.0); } }
    if k.isle.leaving.is_some_and(|l| l < ui.t) { k.isle.leaving = None; }
    if let Some(l) = k.isle.leaving {
        ui.later((l - ui.t) as f32 + 0.01); ui.p.text(462.0, 22.0, "Stop Kelp until you open it again?", SMALL.right().max(180.0), FOAM); if ui.button(id("quit"), "Quit Kelp", 474.0, 7.0, 92.0, 30.0, CORAL, INK, STRONG) && !k.demo { k.quit(); } if ui.button(id("stay"), "Stay", 572.0, 7.0, 68.0, 30.0, SLATE_3, FOAM, STRONG) { k.isle.leaving = None; }
    } else {
        let mut x = 648.0; if ui.icon_button(id("off"), &icons::POWER, "Quit Kelp", x, 22.0, 16.0, 30.0, MIST, false) { k.isle.leaving = Some(ui.t + 5.0); }
        x -= 32.0; if ui.icon_button(id("gear"), &icons::GEAR_SIX, "Settings", x, 22.0, 16.0, 30.0, MIST, false) { k.shut(false); defer(|| prefs::open()); }
        x -= 32.0; let on = k.isle.tab == TAB_NOTES; if ui.icon_button(id_n("tab", TAB_NOTES as u64), if k.set.quiet { &icons::BELL_SLASH } else { &icons::BELL }, &if k.unread > 0 { format!("Notifications, {} new", k.unread) } else { "Notifications".into() }, x, 22.0, 16.0, 30.0, if on { FOAM } else { MIST }, on) { k.isle.turn(if on { TAB_HOME } else { TAB_NOTES }); ui.animate(); } let dot = ui.spring(id("unread"), 0, (k.unread > 0 && !on) as u8 as f32, SURFACE).max(0.0); if dot > 0.02 { ui.p.dot(x + 6.5, 15.5, 5.0 * dot, SLATE); ui.p.dot(x + 6.5, 15.5, 3.5 * dot, GARIBALDI); }
        if let Some(m) = k.mic { x -= 32.0; if ui.icon_button(id("mic"), if m { &icons::MICROPHONE_SLASH } else { &icons::MICROPHONE }, if m { "Microphone is off. Turn it on" } else { "Microphone is on. Turn it off" }, x, 22.0, 16.0, 30.0, if m { CORAL } else { MIST }, false) && !k.demo { k.mic = sys::mute_mic(!m); } }
        if let Some(p) = k.power.percent { x -= 24.0; battery(ui, x - 24.0, 22.0, p, k.power.plugged); ui.p.text(x - 30.0, 22.0, &format!("{p}%"), Style::new(Font::Time, 11.0).right(), if p <= 15 && !k.power.plugged { CORAL } else { MIST }); }
    }
    // Any empty part of the bar is a handle.
    if ui.i.pressed && ui.cursor == Cursor::Arrow && ui.live && ui.over(0.0, 0.0, 680.0, 44.0) { k.lift(ui, (0.0, 0.0)); }
}
/// A small battery that is as full as the real one. `x` is its left side.
fn battery(ui: &mut Ui, x: f32, y: f32, percent: u8, plugged: bool) { let c = if plugged { MINT } else if percent <= 15 { CORAL } else { MIST }; ui.p.round_line(x + 0.75, y - 5.25, 20.5, 10.5, 3.6, 1.5, c.a(0.75)); ui.p.round(x + 22.5, y - 2.0, 2.0, 4.0, 1.0, c.a(0.75)); ui.p.round(x + 2.75, y - 3.25, (16.5 * percent as f32 / 100.0).max(2.0), 6.5, 2.0, c); if plugged { ui.p.icon(&icons::LIGHTNING, x + 11.0, y, 13.0, SLATE); ui.p.icon(&icons::LIGHTNING, x + 11.0, y, 10.0, FOAM); } }

// ---------------------------------------------------------------- camera and screenshots
fn shot(k: &mut Kelp, ui: &mut Ui) {
    const PW: f32 = 304.0; const PH: f32 = 171.0; let (x, y) = (20.0, 48.0); let on = k.cam.is_some(); ui.p.round(x, y, PW, PH, 16.0, SLATE_2); let n = k.cam.as_ref().map_or(0, |c| c.n.load(std::sync::atomic::Ordering::Relaxed)); let one = key("camera"); let mut live = false;
    if n > 0 { if n != k.isle.seen { k.isle.seen = n; if let Some(px) = k.cam.as_ref().and_then(|c| c.small((PW * ui.p.scale) as u32)) { let same = ui.p.pic(one, || None).filter(|p| (p.w, p.h) == (px.w as f32, px.h as f32)); if let Some(p) = same { ui.p.replace(&p, &px); } else { ui.p.forget(one); ui.p.pic(one, || Some(px)); } } } if let Some(p) = ui.p.pic(one, || None) { live = true; ui.p.cover_smooth(&p, x, y, PW, PH, 16.0); } } else if !on { k.isle.seen = 0; ui.p.forget(one); }
    let mut toggle = false; let mut take = false;
    if live {
        let (cx, cy) = (x + PW / 2.0, y + PH - 30.0); let h = ui.hit(id("shutter"), Role::Button, "Take the photo", cx - 24.0, cy - 24.0, 48.0, 48.0); let s = ui.spring(id("shutter"), 0, if h.down { 0.8 } else if h.hover { 1.06 } else { 1.0 }, NUDGE); ui.p.dot(cx, cy, 24.0, SLATE.a(0.35)); ui.p.circle(cx, cy, 20.0, 3.0, FOAM); ui.p.dot(cx, cy, 15.5 * s, FOAM); ui.outline(h, cx - 22.0, cy - 22.0, 44.0, 44.0, 22.0); take = h.click || ui.i.text.contains(' ') && ui.m.focus.is_none();
        ui.p.round(x + 10.0, y + 10.0, 56.0, 22.0, 8.0, SLATE.a(0.72)); ui.p.dot(x + 22.0, y + 21.0, 3.5, GARIBALDI); ui.p.text(x + 31.0, y + 21.0, "Live", Style::new(Font::Bold, 11.0), FOAM);
        let f = 1.0 - (ui.t - k.isle.flash) as f32 / 0.45; if f > 0.0 { ui.p.round(x, y, PW, PH, 16.0, FOAM.a(f * f)); ui.animate(); }
    } else if on { ui.p.icon(&icons::CAMERA, x + PW / 2.0, y + 74.0, 34.0, MOSS); ui.p.text(x + PW / 2.0, y + 110.0, "Starting the camera", BODY.centre(), MIST); ui.later(0.2); } else {
        if k.set.pebble { let (s, t, _) = k.act(ui, "camera", Some(&sprites::WAVE), &sprites::IDLE, 5); let size = ui.p.crisp(0.8); ui.p.save(); ui.p.clip(x, y, PW, PH); ui.p.pebble(s, x + 70.0, y + PH + 1.0, size, t); ui.p.restore(); } else { ui.p.icon(&icons::CAMERA, x + 70.0, y + PH / 2.0, 46.0, MOSS); }
        let bad = !k.cam_trouble.is_empty(); ui.p.block(x + 134.0, y + 36.0, if bad { &k.cam_trouble } else { "The camera is off. It only runs while you can see its picture here." }, SMALL.wrap(156.0, 5, 17.0), if bad { CORAL } else { MIST }); if ui.button(id("camera"), if bad { "Try again" } else { "Turn it on" }, x + 134.0, y + 122.0, 110.0, 34.0, FOAM, SLATE, STRONG) { toggle = true; }
    }
    if take { if let Some(p) = k.cam.as_ref().and_then(|c| c.picture()) { k.isle.flash = ui.t; snip::keep(k, p, true); ui.animate(); } }
    let (rx, rw) = (340.0, 320.0); let shortcut = k.set.snip_shortcut.clone(); let rows: [(&'static Icon, &str, &str); 3] = [(&icons::SELECTION_PLUS, "Part of the screen", &shortcut), (&icons::MONITOR, "Whole screen", ""), (if on { &icons::STOP } else { &icons::CAMERA }, if on { "Turn the camera off" } else { "Photo with the camera" }, "")];
    for (i, (icon, label, note)) in rows.into_iter().enumerate() {
        let y = 48.0 + i as f32 * 52.0; let one = id_n("capture", i as u64); let h = ui.hit(one, Role::Button, label, rx, y, rw, 46.0); let f = ui.spring(one, 0, h.hover as u8 as f32, SETTLE); let s = ui.spring(one, 1, if h.down { 0.97 } else { 1.0 }, NUDGE); ui.p.save(); ui.p.zoom_at(rx + rw / 2.0, y + 23.0, s); ui.p.round(rx, y, rw, 46.0, 14.0, SLATE_2.mix(SLATE_3, f)); ui.p.icon(icon, rx + 26.0, y + 23.0, 19.0, GOLD); ui.p.text(rx + 50.0, y + 23.0, label, STRONG, FOAM); if !note.is_empty() { ui.p.text(rx + rw - 16.0, y + 23.0, note, Style::new(Font::Time, 10.5).right(), MIST); } ui.outline(h, rx, y, rw, 46.0, 14.0); ui.p.restore();
        if h.click && !k.demo { match i { 0 => defer(|| snip::start(false)), 1 => defer(|| snip::start(true)), _ => toggle = true } }
    }
    ui.p.text(rx + 2.0, 213.0, if k.set.save_captures { "Kept in the Pouch, on the clipboard and in Pictures." } else { "Kept in the Pouch and on the clipboard." }, SMALL.max(rw), MIST);
    if toggle && !k.demo { if k.cam.is_some() { k.cam = None; } else { k.cam_trouble.clear(); k.isle.seen = 0; ui.p.forget(one); k.cam = Some(Cam::start(k.bus.clone())); } ui.animate(); }
}

// ---------------------------------------------------------------- now
const L: f32 = 262.0;
const WIDE: f32 = 252.0;
fn now(k: &mut Kelp, ui: &mut Ui, _b: &[f32]) {
    // The mixer is read once a second while it can be seen.
    if (k.isle.mixer || k.players.is_empty()) && !k.demo && ui.t - k.voices_at > 1.0 { k.voices_at = ui.t; if k.isle.loud.is_none() || !ui.i.down { k.isle.loud = sys::loudness(); } k.isle.muted = sys::sound_muted(); k.media.send(Do::Voices); } if k.isle.mixer || k.players.is_empty() { ui.later(1.0); }
    let Some(p) = k.player().cloned() else {
        let some = !k.voices.is_empty(); if k.set.pebble { let (s, t, _) = if some { k.act(ui, "now", None, &sprites::GROOVE, 0) } else { k.act(ui, "now", Some(&sprites::WAVE), &sprites::IDLE, 6) }; let size = ui.p.crisp(1.6); ui.p.pebble(s, 130.0, OPEN_H + 2.0, size, t); } else { ui.p.icon(&icons::VINYL_RECORD, 130.0, 136.0, 72.0, SLATE_3); }
        if some { ui.p.text(L, 68.0, "Sound on this PC", Style::new(Font::Sign, 24.0), FOAM); mixer(k, ui, 104.0, 3); } else { ui.p.text(L, 104.0, "Nothing is playing", Style::new(Font::Sign, 25.0), FOAM); ui.p.block(L, 122.0, if k.media.stuck() { "Windows has stopped telling programs what is playing. Signing out and in again puts that right." } else { "Play something in Spotify, a browser or any other player and it turns up here. Games and calls get a volume slider." }, BODY.wrap(330.0, 3, 19.0), MIST); } return;
    };
    let ms = sys::now(); let mut pos = p.now(ms); if let Some((at, until)) = k.isle.scrub { if ui.t < until || k.isle.grab.is_some() { pos = at; } else { k.isle.scrub = None; } ui.later(0.1); }
    let scene = k.isle.stage.is_some(); let soft = FOAM.mix(MIST, if scene { 0.12 } else { 0.45 });
    // The sleeve takes you to the player. The record beside it follows your hand, both ways.
    let wide = k.isle.cover_wide(); let (sw, sh) = if wide { (214.0, 120.0) } else { (150.0, 150.0) }; let (sx, sy) = (24.0, 131.0 - sh / 2.0); let face = ui.hit(id("sleeve"), Role::Button, &format!("Open {}", p.app_name()), sx, sy, sw, sh);
    let up = ui.spring(id("sleeve"), 0, face.hover as u8 as f32, SETTLE); if up > 0.01 { ui.p.round(sx, sy, sw, sh, 16.0, SLATE.a(0.42 * up)); ui.p.icon(&icons::ARROW_UP_RIGHT, sx + sw / 2.0, sy + sh / 2.0, 22.0 + 4.0 * up, FOAM.a(up)); } ui.outline(face, sx, sy, sw, sh, 16.0); if face.click { k.show_player(); }
    let (cx, cy) = (99.0 + 150.0 * SLIDE, 131.0); let far = ui.i.mouse.map(|m| { let c = ui.p.place(cx, cy); (m.0 - c.0, m.1 - c.1) }).filter(|d| d.0.hypot(d.1) < 75.0);
    if k.set.record && !wide && p.can_seek && p.len > 0 && (far.is_some() || k.isle.grab.is_some()) {
        let h = ui.hit(id("record"), Role::Button, "Record. Drag to move through the song", 176.0, cy - 73.0, 62.0, 146.0); if h.hover || h.down { ui.cursor = Cursor::Grab; }
        let angle = ui.i.mouse.map(|m| { let c = ui.p.place(cx, cy); (m.1 - c.1).atan2(m.0 - c.0) });
        if h.down { if let Some(a) = angle { let was = k.isle.grab.unwrap_or(a); let mut d = a - was; if d > 3.1416 { d -= 6.2832; } if d < -3.1416 { d += 6.2832; } k.isle.rec.held = true; k.isle.rec.angle += d; k.isle.rec.rate.x = (d / SPEED / ui.dt.max(0.004)).clamp(-6.0, 6.0); pos = (pos + (d / SPEED * 1000.0) as i64 * if d.abs() > 0.2 { 2 } else { 1 }).clamp(0, p.len); k.isle.scrub = Some((pos, ui.t + 1.2)); k.isle.grab = Some(a); ui.animate(); } }
    }
    if !ui.i.down && k.isle.grab.take().is_some() { k.isle.rec.held = false; if let Some((at, _)) = k.isle.scrub { k.isle.scrub = Some((at, ui.t + 1.2)); k.media.send(Do::Seek(p.app.clone(), at)); } }

    let mix = k.isle.mixer; let side = ui.spring(id("mixer"), 0, mix as u8 as f32, SETTLE);
    if side > 0.01 { let live = ui.live; ui.live = live && mix; ui.p.save(); ui.p.fade(clamp01(side * 2.0 - 1.0)); ui.p.translate(0.0, (1.0 - side) * 10.0); mixer(k, ui, 66.0, 3); ui.p.restore(); ui.live = live; }
    let show = clamp01(1.0 - side * 2.0); let all = ui.live; ui.live = all && !mix; ui.p.save(); ui.p.fade(show); ui.p.translate(0.0, -side * 10.0);
    // Where it comes from.
    let name = p.app_name(); let many = k.players.len() > 1; k.logo(ui, &p, L + 8.0, 62.0, 17.0, soft); let mut x = L + 23.0; x += ui.p.text(x, 62.0, &name, Style::new(Font::Bold, 11.5).max(110.0), soft);
    if p.live() { ui.p.round(x + 8.0, 54.5, 32.0, 15.0, 5.0, GARIBALDI); ui.p.text(x + 24.0, 62.0, "Live", Style::new(Font::Bold, 10.0).centre(), INK); x += 40.0; }
    if many { let i = k.players.iter().position(|q| q.app == p.app).unwrap_or(0); let next = k.players[(i + 1) % k.players.len()].clone(); let label = format!("{} too", next.app_name()); let w = ui.p.width(&label, Style::new(Font::Bold, 11.5)) + 32.0; let x = x + 10.0; let one = id("switch"); let h = ui.hit(one, Role::Button, &format!("Switch to {}", next.app_name()), x, 51.0, w, 22.0); let f = ui.spring(one, 0, h.hover as u8 as f32, SETTLE); ui.p.round(x, 51.0, w, 22.0, 8.0, FOG.a(0.12 + 0.12 * f)); k.logo(ui, &next, x + 13.0, 62.0, 14.0, FOAM); ui.p.text(x + 23.0, 62.0, &label, Style::new(Font::Bold, 11.5), FOAM); ui.outline(h, x, 51.0, w, 22.0, 8.0); if h.click { k.chosen = Some(next.app); k.isle.scrub = None; } }
    let lines = if k.lyrics.0 == k.song() { k.lyrics.1.clone() } else { vec![] }; let room = if lines.is_empty() { 330.0 } else { WIDE };
    ui.p.text(L, 88.0, &p.title, Style::new(Font::Sign, 24.0).max(room), FOAM); ui.p.text(L, 110.0, if p.artist.is_empty() { if p.live() { "On air" } else if p.video || wide { "Video" } else { "Unknown artist" } } else { &p.artist }, Style::new(Font::Text, 12.5).max(room), soft);
    // Position.
    if p.len > 0 {
        let bar = id("seek"); let h = if p.can_seek { ui.hit_as(bar, Role::Slider, "Position", &format!("{} of {}", clock(pos), clock(p.len)), None, L - 4.0, 124.0, WIDE + 8.0, 22.0) } else { Default::default() }; let fat = ui.spring(bar, 0, (h.hover || h.down) as u8 as f32, NUDGE);
        if h.down { let f = clamp01((h.at.0 - 4.0) / WIDE); pos = (f * p.len as f32) as i64; k.isle.scrub = Some((pos, ui.t + 1.2)); } if h.click && h.hover || (h.focus && (ui.i.key(Key::Left) || ui.i.key(Key::Right))) { if ui.i.key(Key::Left) { pos = (pos - 5000).max(0); } if ui.i.key(Key::Right) { pos = (pos + 5000).min(p.len); } k.isle.scrub = Some((pos, ui.t + 1.2)); k.media.send(Do::Seek(p.app.clone(), pos)); }
        let t = 5.0 + fat * 3.0; let y = 135.0 - t / 2.0; let f = clamp01(pos as f32 / p.len as f32); ui.p.round(L, y, WIDE, t, t / 2.0, FOG.a(0.2)); ui.p.round(L, y, (WIDE * f).max(t), t, t / 2.0, FOAM); if fat > 0.05 { ui.p.dot(L + WIDE * f, 135.0, 6.5 * fat, FOAM); } ui.outline(h, L, 129.0, WIDE, 12.0, 6.0);
        ui.p.text(L, 150.0, &clock(pos), DIGITS, soft); ui.p.text(L + WIDE, 150.0, &clock(p.len), DIGITS.right(), soft); if p.playing { ui.later(((1000 - pos % 1000) as f32 / 1000.0).max(0.02)); }
    }
    // Words.
    if !lines.is_empty() {
        let on = lyrics::at(&lines, pos + 150); let to = on.map_or(-0.4, |i| i as f32); if (k.isle.line.to - to).abs() > 3.0 { k.isle.line.jump(to); } else if k.isle.line.to != to { k.isle.line.aim_with(to, SURFACE); ui.animate(); } let at = k.isle.line.x;
        // Words end above Pebble's headphones.
        let end = if k.set.pebble { OPEN_H - if k.isle.stage.is_some() { GROUND * k.isle.grain } else { 0.0 } - 97.0 * ui.p.crisp(0.8) } else { 160.0 };
        ui.p.save(); ui.p.clip(534.0, 48.0, 128.0, 106.0); for (i, l) in lines.iter().enumerate() { let d = i as f32 - at; if !(-1.4..=2.2).contains(&d) { continue; } let y = 76.0 + d * 46.0; let near = clamp01(1.0 - d.abs()); ui.p.save(); ui.p.fade(((if scene { 0.62 } else { 0.45 }) + near * if scene { 0.38 } else { 0.55 }) * clamp01((y - 40.0) / 24.0) * clamp01((160.0 - y) / 30.0) * clamp01((end - y) / 14.0)); let s = Style::new(Font::Bold, 12.5).wrap(124.0, 3, 15.0); let h = ui.p.height(&l.text, s); ui.p.block(536.0, y - h / 2.0 + 4.0, &l.text, s, soft.mix(FOAM, near)); ui.p.restore(); } ui.p.restore();
        if let Some(n) = lines.get(on.map_or(0, |i| i + 1)).filter(|_| p.playing) { ui.later(((n.at - pos - 150).max(10) as f32 / 1000.0).min(5.0)); }
    }
    ui.p.restore(); ui.live = all;

    // Controls.
    let y = 187.0; let long = p.long(); let off = |on: bool| if on { FOAM } else { FOAM.mix(SLATE, 0.6) };
    if ui.icon_button(id("prev"), if long { &icons::REPLAY_10 } else { &icons::SKIP_BACK }, if long { "Back 10 seconds" } else { "Previous" }, L + 14.0, y, if long { 25.0 } else { 20.0 }, 36.0, off(long || p.can_prev), false) { if long { k.jump(-10_000); } else { k.skip(-1.0); } }
    let play = id("play"); let mid = L + 60.0; let h = ui.hit(play, Role::Button, if p.playing { "Pause" } else { "Play" }, mid - 22.0, y - 22.0, 44.0, 44.0); let s = ui.spring(play, 0, if h.down { 0.86 } else if h.hover { 1.06 } else { 1.0 }, NUDGE); let f = clamp01(ui.spring(play, 1, p.playing as u8 as f32, NUDGE));
    ui.p.save(); ui.p.zoom_at(mid, y, s); ui.p.round(mid - 22.0, y - 22.0, 44.0, 44.0, 22.0, FOAM); ui.p.save(); ui.p.fade(f); ui.p.icon(&icons::PAUSE, mid, y, 20.0 * (0.4 + 0.6 * f), SLATE); ui.p.restore(); ui.p.save(); ui.p.fade(1.0 - f); ui.p.icon(&icons::PLAY, mid + 1.0, y, 20.0 * (1.0 - 0.6 * f), SLATE); ui.p.restore(); ui.outline(h, mid - 22.0, y - 22.0, 44.0, 44.0, 22.0); ui.p.restore(); if h.click { k.toggle_music(); if k.demo { if let Some(p) = k.players.first_mut() { p.pos = p.now(ms); p.at = ms; p.playing = !p.playing; } } }
    if ui.icon_button(id("next"), if long { &icons::FORWARD_30 } else { &icons::SKIP_FORWARD }, if long { "Forward 30 seconds" } else { "Next" }, L + 106.0, y, if long { 25.0 } else { 20.0 }, 36.0, off(long || p.can_next), false) { if long { k.jump(30_000); } else { k.skip(1.0); } }
    if ui.icon_button(id("theme"), &icons::IMAGES, &format!("Scene: {}. Change it", k.set.theme.name()), L + 168.0, y, 18.0, 36.0, FOAM, false) { let n = Theme::ALL.iter().position(|t| *t == k.set.theme).unwrap_or(0); k.set.theme = Theme::ALL[(n + 1) % Theme::ALL.len()]; if !k.demo { sys::write("settings.json", k.set.to_text().as_bytes()); } }
    let names = ["Ring", "Tide", "Kelp"]; if ui.icon_button(id("viz"), &icons::WAVES, &format!("Visualizer: {}. Change it", names[k.isle.viz]), L + 204.0, y, 18.0, 36.0, FOAM, false) { k.isle.viz = (k.isle.viz + 1) % 3; k.set.viz = [kelp_core::settings::Viz::Ring, kelp_core::settings::Viz::Tide, kelp_core::settings::Viz::Kelp][k.isle.viz]; if !k.demo { sys::write("settings.json", k.set.to_text().as_bytes()); } }
    let quiet = *k.isle.muted.get_or_insert_with(|| sys::sound_muted().unwrap_or(false)); if ui.icon_button(id("sound"), if quiet { &icons::SPEAKER_SLASH } else { &icons::SPEAKER_HIGH }, if mix { "Back to the song" } else { "Volume of every app" }, L + 240.0, y, 18.0, 36.0, if quiet { CORAL } else { FOAM }, mix) { k.isle.mixer = !mix; k.voices_at = -9.0; }
    if k.set.pebble { let (s, t, _) = if p.playing { k.act(ui, "now", Some(&sprites::PHONES), &sprites::DANCE, 0) } else { k.act(ui, "now", None, &sprites::IDLE, 0) }; let size = ui.p.crisp(0.8); let low = if k.isle.stage.is_some() { let y = OPEN_H - GROUND * k.isle.grain; ui.p.oval(622.0, y - 0.5, 30.0, 3.4, Colour::hex(0).a(0.28)); y + 2.0 } else { OPEN_H }; ui.p.pebble(s, if low < OPEN_H { 614.0 } else { 624.0 }, low, size, t); }
}
/// One slider for everything, and one for each program that makes sound.
fn mixer(k: &mut Kelp, ui: &mut Ui, top: f32, rows: usize) {
    let all = Voice { name: "Everything".into(), pid: 0, pids: vec![], volume: k.isle.loud.unwrap_or(1.0), muted: k.isle.muted.unwrap_or(false) }; let list: Vec<Voice> = std::iter::once(all).chain(k.voices.iter().cloned()).collect(); let most = list.len().saturating_sub(rows); if ui.over(L, top - 20.0, 320.0, rows as f32 * 34.0) && ui.i.wheel != 0.0 { k.isle.voice_at = (k.isle.voice_at as i32 - ui.i.wheel.signum() as i32).clamp(0, most as i32) as usize; } k.isle.voice_at = k.isle.voice_at.min(most);
    for (i, v) in list.iter().skip(k.isle.voice_at).take(rows).enumerate() {
        let y = top + i as f32 * 34.0; let one = key(("voice", &v.name)); ui.p.text(L, y, &v.name, STRONG.max(94.0), if v.muted { MIST } else { FOAM }); let (x, w) = (L + 106.0, 172.0);
        let h = ui.hit_as(one, Role::Slider, &format!("Volume of {}", v.name), &format!("{:.0}%", v.volume * 100.0), None, x - 4.0, y - 13.0, w + 8.0, 26.0); let fat = ui.spring(one, 0, (h.hover || h.down) as u8 as f32, NUDGE); let mut to = None; if h.down { to = Some(clamp01((h.at.0 - 4.0) / w)); } if h.focus { if ui.i.key(Key::Left) { to = Some((v.volume - 0.05).max(0.0)); } if ui.i.key(Key::Right) { to = Some((v.volume + 0.05).min(1.0)); } }
        let f = to.unwrap_or(v.volume); let t = 5.0 + fat * 3.0; ui.p.round(x, y - t / 2.0, w, t, t / 2.0, FOG.a(0.2)); if f > 0.005 { ui.p.round(x, y - t / 2.0, (w * f).max(t), t, t / 2.0, if v.muted { MIST } else { FOAM }); } ui.p.dot(x + w * f, y, 5.0 + 2.0 * fat, if v.muted { MIST } else { FOAM }); ui.outline(h, x, y - 8.0, w, 16.0, 8.0);
        if let Some(f) = to.filter(|f| (f - v.volume).abs() > 0.004) { if v.pid == 0 { k.isle.loud = Some(f); if !k.demo { sys::set_loudness(f); } } else { if let Some(x) = k.voices.iter_mut().find(|x| x.name == v.name) { x.volume = f; } k.media.send(Do::Volume(v.pids.clone(), f)); } k.voices_at = ui.t; }
        if ui.icon_button(key(("hush", &v.name)), if v.muted { &icons::SPEAKER_SLASH } else { &icons::SPEAKER_HIGH }, &format!("{} {}", if v.muted { "Unmute" } else { "Mute" }, v.name), x + w + 24.0, y, 16.0, 28.0, if v.muted { CORAL } else { MIST }, false) { if v.pid == 0 { if !k.demo { k.isle.muted = sys::mute_sound(!v.muted); } } else { if let Some(x) = k.voices.iter_mut().find(|x| x.name == v.name) { x.muted = !v.muted; } k.media.send(Do::Mute(v.pids.clone(), !v.muted)); } k.voices_at = ui.t; }
    }
    if most > 0 { let h = rows as f32 * 34.0 - 14.0; let t = h * rows as f32 / list.len() as f32; ui.p.round(L + 322.0, top - 10.0 + (h - t) * k.isle.voice_at as f32 / most as f32, 3.0, t, 1.5, FOG.a(0.3)); }
}

// ---------------------------------------------------------------- pouch
pub fn what(i: &Item) -> (&'static Icon, String) {
    let ext = i.files.first().and_then(|f| f.rsplit(['\\', '/']).next()?.rsplit_once('.')).map(|e| e.1.to_uppercase()).unwrap_or_default();
    match i.kind { What::Text => (&icons::TEXT_T, "Text".into()), What::Code => (&icons::CODE, "Code".into()), What::Link => (&icons::LINK, "Link".into()), What::Colour => (&icons::PALETTE, "Colour".into()), What::Image => (&icons::IMAGE, format!("{} by {}", i.size.0, i.size.1)),
        What::Files if i.files.len() > 1 => (&icons::FOLDER, format!("{} files", i.files.len())), What::Files => { let dir = ext.is_empty() || ext.len() > 5; (if ext == "PDF" { &icons::FILE_PDF } else if dir { &icons::FOLDER } else { &icons::FILE }, if dir { "Folder".into() } else { ext }) } }
}
fn pouch(k: &mut Kelp, ui: &mut Ui) {
    if std::mem::take(&mut k.isle.to_find) { ui.focus(id("find")); }
    // The arrows choose and Enter takes, even while the search field has the focus.
    let mut step = 0i32; let mut take = false; if k.isle.pick.is_some() && ui.live { ui.i.keys.retain(|q| match q { Key::Left => { step -= 1; false } Key::Right => { step += 1; false } Key::Enter => { take = true; false } _ => true }); }
    let mut x = 20.0; let s = STRONG;
    for (n, (_, name)) in FILTERS.iter().enumerate() {
        let w = ui.p.width(name, s) + 22.0; let one = id_n("filter", n as u64); let r = ui.hit_as(one, Role::Radio, &format!("Show {name}"), "", Some(n == k.isle.filter), x, 48.0, w, 28.0); let on = ui.spring(one, 0, (n == k.isle.filter) as u8 as f32, SETTLE); let hov = ui.spring(one, 1, r.hover as u8 as f32, SETTLE);
        ui.p.round(x, 48.0, w, 28.0, 10.0, SLATE_3.a(hov).mix(FOAM, on)); ui.p.text(x + w / 2.0, 62.0, name, s.centre(), MIST.mix(FOAM, hov).mix(SLATE, on)); ui.outline(r, x, 48.0, w, 28.0, 10.0); if r.click { k.isle.filter = n; k.isle.scroll.jump(0.0); } x += w + 4.0;
    }
    let mut find = std::mem::take(&mut k.isle.find); let (changed, _, _) = ui.field(id("find"), "Search the Pouch", &mut find, "Search", 500.0, 47.0, 160.0, 30.0, BODY, true); if find.is_empty() { ui.p.icon(&icons::MAGNIFYING_GLASS, 642.0, 62.0, 13.0, MIST); } k.isle.find = find; if changed { k.isle.scroll.jump(0.0); if k.isle.pick.is_some() { k.isle.pick = Some(0); } }
    let items: Vec<Item> = k.pouch.view(FILTERS[k.isle.filter].0, &k.isle.find).into_iter().cloned().collect();
    if items.is_empty() {
        let (a, b) = if !k.isle.find.is_empty() { ("Nothing matches", "Try another word, or show all kinds.") } else if FILTERS[k.isle.filter].0 != Filter::All { ("None of these yet", "Copy or drop one and it appears here.") } else { ("An empty pouch", "Drop a file here, or copy something. Pebble keeps it safe until you need it.") };
        if k.set.pebble { let (s, t, _) = k.act(ui, "pouch", Some(&sprites::WAVE), &sprites::IDLE, 5); let size = ui.p.crisp(1.6); ui.p.pebble(s, 88.0, OPEN_H + 2.0, size, t); } else { ui.p.icon(&icons::TOTE, 96.0, 160.0, 56.0, SLATE_3); } ui.p.text(176.0, 138.0, a, Style::new(Font::Sign, 22.0), FOAM); ui.p.text(176.0, 164.0, b, BODY, MIST); return;
    }
    if let Some(p) = k.isle.pick { let p = (p.min(items.len() - 1) as i32 + step).clamp(0, items.len() as i32 - 1) as usize; k.isle.pick = Some(p); if take { return k.paste(items[p].clone()); } if step != 0 { let x = p as f32 * 130.5; let to = k.isle.scroll.to.clamp((x - 522.0).max(0.0), x); k.isle.scroll.aim(to); ui.animate(); } if FILTERS[k.isle.filter].0 != Filter::Files { ui.p.text(488.0, 62.0, if k.set.paste_on_pick { "Enter pastes" } else { "Enter copies" }, SMALL.right(), MIST); } }
    let files: Vec<&Item> = items.iter().filter(|i| i.kind == What::Files).collect(); let most = (items.len() as f32 * 130.5 - 652.5).max(0.0);
    if ui.over(0.0, 80.0, 680.0, 156.0) && ui.i.wheel != 0.0 { let to = (k.isle.scroll.to - ui.i.wheel * 130.5).clamp(0.0, most); k.isle.scroll.aim(to); ui.animate(); } if k.isle.scroll.to > most { k.isle.scroll.aim(most); ui.animate(); }
    if FILTERS[k.isle.filter].0 == Filter::Files && files.len() > 1 { let all = Item { kind: What::Files, files: files.iter().flat_map(|i| i.files.clone()).collect(), ..Default::default() }; let h = ui.hit(id("all"), Role::Button, "Drag all files", 396.0, 48.0, 92.0, 28.0); ui.p.round(396.0, 48.0, 92.0, 28.0, 10.0, SLATE_3); ui.p.text(442.0, 62.0, "Drag all", s.centre(), FOAM); if h.drag.is_some_and(|d| d.0.hypot(d.1) > 6.0) { pull(k, ui, all); } }
    ui.p.save(); ui.p.clip(0.0, 78.0, 680.0, 158.0); ui.hits_in(Some((0.0, 78.0, 680.0, 158.0))); let off = k.isle.scroll.x;
    for (n, it) in items.iter().enumerate() {
        let one = id_n("tile", it.id); let seat = n as f32 * 130.5; let x0 = { if ui.t - k.isle.caught < 0.4 && n == 0 && it.at > sys::now() - 1500 { ui.jump(one, 0, -150.0, SURFACE); } ui.spring(one, 0, seat, SURFACE) } + 20.0 - off; if !(-130.0..690.0).contains(&x0) { continue; }
        tile(k, ui, it, one, x0); let on = ui.spring(one, 4, (k.isle.pick == Some(n)) as u8 as f32, SETTLE); if on > 0.02 { ui.p.round_line(x0 - 3.0, 81.0, 124.0, 90.0, 17.0, 2.5, GOLD.a(on)); }
    } ui.hits_in(None); ui.p.restore();
    // Soft edges show that there is more.
    for (a, x, d) in [(off / 60.0, 0.0, 1.0f32), ((most - off) / 60.0, 680.0, -1.0)] { if a > 0.01 { for i in 0..8 { ui.p.rect(if d > 0.0 { x + i as f32 * 3.0 } else { x - 3.0 - i as f32 * 3.0 }, 80.0, 3.0, 156.0, SLATE.a(clamp01(a) * (1.0 - i as f32 / 8.0))); } } }
}
fn tile(k: &mut Kelp, ui: &mut Ui, it: &Item, one: u64, x: f32) {
    let (icon, kind) = what(it); let name = it.name(); let h = ui.hit(one, Role::Button, &format!("{name}, {kind}. Copy"), x, 84.0, 118.0, 132.0); let hov = ui.spring(one, 1, h.hover as u8 as f32, SETTLE); let s = ui.spring(one, 2, if h.down { 0.95 } else { 1.0 }, NUDGE);
    ui.p.save(); ui.p.zoom_at(x + 59.0, 126.0, s); ui.p.translate(0.0, -2.0 * hov);
    let pic = if k.no_thumb.contains(&it.id) || !matches!(it.kind, What::Image | What::Files) { None } else { let p = ui.p.pic(key(("thumb", it.id)), || clip::thumb(it)); if p.is_none() { k.no_thumb.insert(it.id); } p };
    if let Some(p) = pic { ui.p.cover(&p, x, 84.0, 118.0, 84.0, 14.0, 0.5); } else if let Some(c) = (it.kind == What::Colour).then(|| kelp_core::pouch::colour(&it.text)).flatten() { let c = Colour { r: c[0] as f32 / 255.0, g: c[1] as f32 / 255.0, b: c[2] as f32 / 255.0, a: 1.0 }; ui.p.round(x, 84.0, 118.0, 84.0, 14.0, c); ui.p.round_line(x + 0.5, 84.5, 117.0, 83.0, 13.5, 1.0, FOG.a(0.14)); }
    else { ui.p.round(x, 84.0, 118.0, 84.0, 14.0, SLATE_2.mix(SLATE_3, hov)); if matches!(it.kind, What::Text | What::Code) { let st = if it.kind == What::Code { Style::new(Font::Time, 9.0) } else { Style::new(Font::Text, 11.0) }; ui.p.block(x + 11.0, 92.0, it.text.trim(), st.wrap(96.0, 5, 14.0), if it.kind == What::Code { GOLD } else { FOG }); } else { ui.p.icon(icon, x + 59.0, 126.0, 32.0, GOLD); } }
    ui.p.text(x, 182.0, &name, STRONG.max(118.0), FOAM); let copied = k.isle.copied.is_some_and(|c| c.0 == it.id && ui.t < c.1); if copied { ui.later(0.2); } ui.p.text(x, 200.0, if copied { "Copied" } else { &kind }, SMALL.max(118.0), if copied { MINT } else { MIST }); ui.outline(h, x, 84.0, 118.0, 84.0, 14.0);
    let mut used = false; if hov > 0.05 || it.pinned { ui.p.save(); ui.p.fade(if it.pinned { 1.0 } else { hov }); ui.p.round(x + 6.0, 90.0, 26.0, 26.0, 9.0, SLATE.a(0.82)); ui.p.restore(); ui.p.save(); ui.p.fade(if it.pinned { 1.0 } else { hov }); if ui.icon_button(id_n("pin", it.id), &icons::PUSH_PIN, if it.pinned { "Unpin" } else { "Pin" }, x + 19.0, 103.0, 13.0, 26.0, if it.pinned { GOLD } else { FOAM }, false) { k.pouch.pin(it.id); k.save_pouch(); used = true; } ui.p.restore(); }
    if hov > 0.05 { ui.p.save(); ui.p.fade(hov); ui.p.round(x + 86.0, 90.0, 26.0, 26.0, 9.0, SLATE.a(0.82)); if ui.icon_button(id_n("bin", it.id), &icons::TRASH, "Remove", x + 99.0, 103.0, 13.0, 26.0, FOAM, false) { k.pouch.remove(it.id); ui.p.forget(key(("thumb", it.id))); k.save_pouch(); used = true; } ui.p.restore(); }
    ui.p.restore(); let over = ui.over(x + 4.0, 86.0, 30.0, 32.0) || ui.over(x + 84.0, 86.0, 30.0, 32.0); if used || over && !h.focus { return; }
    if h.drag.is_some_and(|d| d.0.hypot(d.1) > 6.0) { return pull(k, ui, it.clone()); }
    if h.double && matches!(it.kind, What::Link | What::Files) { let t = if it.kind == What::Link { it.text.trim().to_string() } else { it.files[0].clone() }; k.shut(false); defer(move || sys::launch(&t)); return; }
    if h.click && k.isle.pick.is_some() { return k.paste(it.clone()); }
    if h.click { k.isle.copied = Some((it.id, ui.t + 1.4)); let i = it.clone(); if !k.demo { defer(move || { clip::copy(&i); }); } ui.kick(one, 2, -2.0); }
    if h.right { menu(k, it.clone()); }
}
/// Hands an item to Windows to drag. The button state is settled first, because Windows takes over the mouse.
fn pull(k: &mut Kelp, ui: &mut Ui, it: Item) { ui.i.down = false; ui.i.mouse = None; k.hold = true; if !k.demo { defer(move || { clip::drag_out(&it); crate::app::with(|k| { k.hold = false; k.drag = false; }); kelp_ui::host::wake(crate::app::ISLAND); }); } }
fn menu(k: &mut Kelp, it: Item) {
    k.hold = true; let file = it.kind == What::Files; let link = it.kind == What::Link;
    defer(move || { let Some(h) = kelp_ui::host::hwnd(crate::app::ISLAND) else { return }; let open = if link { "Open link" } else { "Open" }; let mut v = vec![("Copy", 0)]; if file || link { v.push((open, 1)); } if file { v.push(("Show in folder", 2)); v.push(("Copy path", 3)); } v.push((if it.pinned { "Unpin" } else { "Pin" }, 4)); v.push(("Remove", 5)); let lines: Vec<(&str, bool)> = v.iter().map(|x| (x.0, false)).collect();
        match sys::menu(h, &lines).map(|i| v[i].1) { Some(0) => { clip::copy(&it); } Some(1) => sys::launch(if link { it.text.trim() } else { &it.files[0] }), Some(2) => sys::reveal(&it.files[0]), Some(3) => { kelp_ui::host::copy_text(&it.files.join("\r\n")); } Some(4) => crate::app::with(|k| { k.pouch.pin(it.id); k.save_pouch(); }), Some(5) => crate::app::with(|k| { k.pouch.remove(it.id); k.save_pouch(); }), _ => {} }
        crate::app::with(|k| k.hold = false); kelp_ui::host::wake(crate::app::ISLAND); });
}

// ---------------------------------------------------------------- time
fn time(k: &mut Kelp, ui: &mut Ui) {
    let ms = sys::now(); let main = k.timers.main(ms).cloned(); let big = |n: usize| if n > 7 { 47.0 } else if n > 5 { 58.0 } else { 76.0 };
    let label = match (&main, &k.isle.said) { (_, Some((s, u))) if *u > ui.t => { ui.later((*u - ui.t) as f32); s.clone() } (Some(m), _) if m.kind == Kind::Focus => format!("Focus, round {} of 4", k.timers.rounds % 4 + 1), (Some(m), _) => m.name.clone(), _ if k.timers.rounds > 0 && k.timers.day == sys::local().day() => format!("{} focus round{} today", k.timers.rounds, if k.timers.rounds == 1 { "" } else { "s" }), _ => "Ready when you are".into() };
    ui.p.text(22.0, 60.0, &label, BODY.max(400.0), FOG); let d = match &main { Some(m) => clock(m.value(ms) + if m.kind == Kind::Stopwatch { 0 } else { 999 }), None => format!("{}:00", k.set.focus_minutes) };
    ui.p.text(18.0, 116.0, &d, Style::new(Font::Time, big(d.len())).track(-0.06), if main.as_ref().is_some_and(|m| m.running()) { FOAM } else { FOG.mix(MOSS, 0.35) }); if let Some(m) = main.as_ref().filter(|m| m.running()) { let v = m.value(ms); ui.later(if m.kind == Kind::Stopwatch { 1000 - v % 1000 } else { v % 1000 + 1 } as f32 / 1000.0); }
    let x = 446.0; let mut len = vec![5, 25, 50]; if !len.contains(&k.set.focus_minutes) { len[1] = k.set.focus_minutes; len.sort(); }
    for (i, m) in len.iter().enumerate() { let on = main.as_ref().is_some_and(|t| t.kind == Kind::Focus && t.total == *m as i64 * 60_000) || (main.is_none() && *m == k.set.focus_minutes); let go = ui.button(id_n("len", i as u64), &m.to_string(), x + i as f32 * 73.4, 48.0, 67.2, 34.0, if on { GOLD } else { SLATE_3 }, if on { INK } else { FOAM }, Style::new(Font::Time, 13.0)); ui.named(&format!("Focus for {m} minutes")); if go { k.start_timer(Kind::Focus, "Focus", *m as i64 * 60_000); } }
    match &main {
        Some(m) => { let (a, w) = (m.id, 86.0); if ui.button(id("pause"), if m.running() { "Pause" } else { "Carry on" }, x, 90.0, w, 34.0, SLATE_3, FOAM, STRONG) { k.timers.toggle(a, ms); k.save_timers(); }
            if m.kind == Kind::Stopwatch { if ui.button(id("again"), "Restart", x + w + 6.0, 90.0, w, 34.0, SLATE_3, FOAM, STRONG) { k.timers.remove(a); k.start_timer(Kind::Stopwatch, "Stopwatch", 0); } } else if ui.button(id("more"), "Add 5 min", x + w + 6.0, 90.0, w, 34.0, SLATE_3, FOAM, STRONG) { k.timers.add(a, 300_000); k.save_timers(); k.isle.splash(560.0, 110.0); }
            let stop = ui.button(id("stop"), "", x + 184.0, 90.0, 30.0, 34.0, SLATE_3, FOAM, STRONG); ui.named("Stop this timer"); if stop { k.timers.remove(a); k.save_timers(); k.isle.splash(310.0, -160.0); } ui.p.icon(&icons::X, x + 199.0, 107.0, 12.0, FOAM); }
        None => { let rest = k.isle.cheering(ui.t) || k.timers.rounds > 0; if ui.button(id("go"), "Start focus", x, 90.0, 104.0, 34.0, FOAM, SLATE, STRONG) { let m = k.set.focus_minutes as i64; k.start_timer(Kind::Focus, "Focus", m * 60_000); } if rest { if ui.button(id("rest"), "Take a break", x + 110.0, 90.0, 104.0, 34.0, SLATE_3, FOAM, STRONG) { let m = k.set.break_minutes as i64; k.start_timer(Kind::Break, "Break", m * 60_000); } } else if ui.button(id("watch"), "Stopwatch", x + 110.0, 90.0, 104.0, 34.0, SLATE_3, FOAM, STRONG) { k.start_timer(Kind::Stopwatch, "Stopwatch", 0); } }
    }
    let mut t = std::mem::take(&mut k.isle.typing); let (ch, go, _) = ui.field(id("typed"), "New timer, for example 25m tea", &mut t, if k.isle.typo { "Try 25m tea, or at 17:30" } else { "25m tea, or at 17:30 call" }, x, 132.0, 214.0, 34.0, BODY, true); if ch { k.isle.typo = false; } if go { if k.typed(&t) { t.clear(); } else { k.isle.typo = true; } } k.isle.typing = t; if k.isle.typo { ui.p.round_line(x, 132.0, 214.0, 34.0, 11.0, 1.8, CORAL); }
    let others: Vec<_> = k.timers.list.iter().filter(|t| Some(t.id) != main.as_ref().map(|m| m.id)).cloned().collect();
    for (i, o) in others.iter().take(2).enumerate() {
        let y = 186.0 + i as f32 * 26.0; if i == 1 && others.len() > 2 { ui.p.text(x + 4.0, y, &format!("and {} more", others.len() - 1), BODY, FOG); break; } let one = id_n("other", o.id); let h = ui.hit(one, Role::Button, &format!("{}, {}. {}", o.name, clock(o.value(ms)), if o.running() { "Pause" } else { "Carry on" }), x, y - 12.0, 184.0, 24.0); if h.hover { ui.p.round(x - 4.0, y - 12.0, 222.0, 24.0, 8.0, ABYSS.a(0.4)); } if h.click { k.timers.toggle(o.id, ms); k.save_timers(); }
        ui.p.icon(match o.kind { Kind::Alarm => &icons::BELL, Kind::Stopwatch => &icons::TIMER, _ => &icons::HOURGLASS }, x + 8.0, y, 14.0, FOAM); ui.p.text(x + 24.0, y, &o.name, STRONG.max(100.0), FOAM); ui.p.text(x + 186.0, y, &clock(o.value(ms) + if o.kind == Kind::Stopwatch { 0 } else { 999 }), Style::new(Font::Time, 12.5).right(), if o.running() { FOAM } else { FOG }); if ui.icon_button(id_n("drop", o.id), &icons::X, &format!("Remove {}", o.name), x + 203.0, y, 10.0, 22.0, FOG, false) { k.timers.remove(o.id); k.save_timers(); } ui.later(0.25);
    }
}

// ---------------------------------------------------------------- agents
fn agents(k: &mut Kelp, ui: &mut Ui) {
    let list: Vec<Session> = k.agents.sorted().into_iter().cloned().collect(); if list.is_empty() || k.isle.new_agent { return start(k, ui, list.is_empty()); }
    // Someone waiting for an answer comes first, unless the person picked another one.
    let sel = list.iter().find(|s| Some(&s.key) == k.isle.agent.as_ref()).or(list.first()).unwrap().clone(); if k.isle.agent.is_none() || !list.iter().any(|s| Some(&s.key) == k.isle.agent.as_ref()) { k.isle.agent = Some(sel.key.clone()); }
    let now = sys::now(); ui.p.round(20.0, 48.0, 30.0, 30.0, 10.0, SLATE_3); ui.p.icon(brand(sel.agent), 35.0, 63.0, 17.0, FOAM); let w = ui.p.text(60.0, 63.0, sel.agent.name(), STRONG, FOAM); ui.p.text(68.0 + w, 63.0, &sel.folder, SMALL.max(150.0), MIST);
    let word = if sel.state == State::Done { if now - sel.since > 60_000 { format!("Done {} ago", ago(now - sel.since)) } else { "Done".into() } } else if sel.ask.is_some() || sel.state == State::Waiting { "Needs an answer".into() } else if sel.state == State::Error { "Stopped".into() } else { format!("{} {}", sel.state.word(), clock(now - sel.since)) }; let c = match sel.state { State::Waiting => GARIBALDI, State::Done => MINT, State::Error => CORAL, _ => GOLD }; let w = ui.p.text(448.0, 63.0, &word, STRONG.right(), FOAM); ui.p.dot(448.0 - w - 10.0, 63.0, 4.0, c); if matches!(sel.state, State::Working | State::Thinking) { ui.later(0.5); }
    let fresh = ui.t - k.isle.opened_at.max(k.isle.asked_at) < 0.4; if fresh { ui.later(0.1); } let can_show = k.isle.windows.contains_key(&sel.key);
    if let Some(a) = sel.ask.clone() {
        ui.p.block(20.0, 88.0, &a.title, Style::new(Font::Bold, 16.5).wrap(428.0, 2, 21.0), FOAM); let th = ui.p.height(&a.title, Style::new(Font::Bold, 16.5).wrap(428.0, 2, 21.0)); let top = 94.0 + th; let room = (172.0 - top).max(30.0);
        if !a.detail.is_empty() { // The whole command, always. Long ones scroll.
            ui.p.round(20.0, top, 428.0, room, 10.0, SLATE_2); let s = MONO.wrap(404.0, 60, 17.0); let h = ui.p.height(&a.detail, s); let most = (h - room + 14.0).max(0.0); if ui.over(20.0, top, 428.0, room) && ui.i.wheel != 0.0 { let to = (k.isle.read_at.to - ui.i.wheel * 34.0).clamp(0.0, most); k.isle.read_at.aim(to); ui.animate(); } if k.isle.read_at.to > most { k.isle.read_at.jump(most); }
            ui.p.save(); ui.p.clip(22.0, top + 2.0, 424.0, room - 4.0); ui.p.block(32.0, top + if most > 0.0 { 6.0 } else { (room - h) / 2.0 } - k.isle.read_at.x, &a.detail, s, GOLD); ui.p.restore(); if most > 0.0 { let t = room * room / (room + most); ui.p.round(441.0, top + 3.0 + (room - 6.0 - t) * k.isle.read_at.x / most, 3.0, t, 1.5, MOSS); }
        }
        let mut x = 20.0; let mut first = true; for (i, ch) in a.choices.iter().enumerate() { let w = ui.p.width(&ch.label, STRONG) + 28.0; if x + w > 448.0 { break; } let hot = ch.yes && first; if ch.yes { first = false; } if ui.button(id_n("choice", a.id * 8 + i as u64), &ch.label, x, 182.0, w, 34.0, if hot { GARIBALDI } else { SLATE_3 }, if hot { INK } else { FOAM }, STRONG) && !fresh { k.answer(a.id, &ch.id, ch.yes); if ch.yes { k.isle.bubbles(200.0, 16); } k.isle.read_at.jump(0.0); } x += w + 6.0; }
        if can_show && x + 108.0 < 450.0 && ui.button(id("term"), "Go to terminal", x, 182.0, 112.0, 34.0, SLATE_3, FOAM, STRONG) { k.to_terminal(&sel.key); }
    } else {
        let text = if sel.ours { k.acps.iter().find(|l| l.key == sel.key).map(|l| l.talk.text.trim().to_string()).filter(|t| !t.is_empty()).unwrap_or(sel.summary.clone()) } else { sel.summary.clone() }; let (first, pose): (Option<&'static sprites::Sheet>, _) = match sel.state { State::Working | State::Thinking => (None, &sprites::WORK), State::Waiting => (Some(&sprites::WAVE), &sprites::IDLE), State::Done if now - sel.since < 20_000 => (Some(&sprites::WAVE), &sprites::GROOVE), _ => (None, &sprites::IDLE) };
        let wide = if k.set.pebble { 316.0 } else { 428.0 }; let lines = if sel.ours { 80 } else { 4 }; let s = if sel.ours { BODY.wrap(wide, lines, 19.0) } else { Style::new(Font::Bold, 15.5).wrap(wide, lines, 21.0) }; let (top, room) = (88.0, if sel.ours { 80.0 } else { 88.0 }); let h = ui.p.height(&text, s); let most = ((h - room) / 19.0).ceil().max(0.0) * 19.0; let at_end = k.isle.read_at.to >= most - 40.0 || sel.state != State::Done;
        if ui.over(20.0, top, wide, room) && ui.i.wheel != 0.0 { let to = (k.isle.read_at.to - ui.i.wheel * 38.0).clamp(0.0, most); k.isle.read_at.aim(to); ui.animate(); } else if sel.ours && at_end && k.isle.read_at.to != most && sel.state != State::Done { k.isle.read_at.aim(most); ui.animate(); } if k.isle.read_at.to > most { k.isle.read_at.jump(most); }
        ui.p.save(); ui.p.clip(18.0, top, wide + 4.0, room); ui.p.block(20.0, top - k.isle.read_at.x, &text, s, FOAM); ui.p.restore(); if k.set.pebble { let (s, t, _) = k.act(ui, "agent", first, pose, 0); let size = ui.p.crisp(0.8); ui.p.pebble(s, 398.0, 174.0, size, t); }
        if sel.ours { let busy = matches!(sel.state, State::Working | State::Thinking); let mut r = std::mem::take(&mut k.isle.reply); let (_, go, _) = ui.field(id("reply"), "Message", &mut r, if busy { "Working on it" } else { "What next?" }, 20.0, 182.0, 344.0, 34.0, BODY, true); if go && !busy && !r.trim().is_empty() { let key = sel.key.clone(); k.reply_agent(&key, r.trim()); r.clear(); } k.isle.reply = r; if ui.button(id("halt"), if busy { "Stop" } else { "End" }, 370.0, 182.0, 78.0, 34.0, SLATE_3, FOAM, STRONG) { let key = sel.key.clone(); k.stop_agent(&key); } }
        else { let mut x = 20.0; if can_show { if ui.button(id("term"), "Go to terminal", x, 182.0, 116.0, 34.0, SLATE_3, FOAM, STRONG) { k.to_terminal(&sel.key); } x += 122.0; } if ui.button(id("hide"), "Hide", x, 182.0, 62.0, 34.0, SLATE_3, FOAM, STRONG) { k.agents.close(&sel.key); } }
    }
    // Everyone else.
    let others: Vec<&Session> = list.iter().filter(|s| s.key != sel.key).collect(); let x = 464.0; if ui.over(x, 48.0, 196.0, 130.0) && ui.i.wheel != 0.0 && others.len() > 2 { k.isle.list_at = (k.isle.list_at as i32 - ui.i.wheel.signum() as i32).clamp(0, others.len() as i32 - 2) as usize; } if others.len() <= 2 { k.isle.list_at = 0; }
    for (i, o) in others.iter().skip(k.isle.list_at).take(2).enumerate() { let y = 48.0 + i as f32 * 66.0; let one = key(("agent", &o.key)); let h = ui.hit(one, Role::Button, &format!("{}, {}, {}", o.agent.name(), o.folder, o.state.word()), x, y, 196.0, 60.0); let hov = ui.spring(one, 0, h.hover as u8 as f32, SETTLE); ui.p.round(x, y, 196.0, 60.0, 14.0, SLATE_2.mix(SLATE_3, hov)); ui.p.icon(brand(o.agent), x + 24.0, y + 30.0, 17.0, FOAM); let w = ui.p.text(x + 46.0, y + 21.0, if o.folder.is_empty() { o.agent.name() } else { o.agent.short() }, STRONG.max(140.0), FOAM); ui.p.text(x + 52.0 + w, y + 21.0, &o.folder, SMALL.max((134.0 - w).max(10.0)), MIST); let line = if o.state == State::Waiting { "Needs an answer".into() } else if o.helpers > 0 { format!("{} helpers, {}", o.helpers, ago(now - o.since)) } else { o.summary.clone() }; ui.p.text(x + 46.0, y + 40.0, &line, SMALL.max(140.0), match o.state { State::Waiting | State::Error => CORAL, State::Done => MINT, _ => MIST }); ui.outline(h, x, y, 196.0, 60.0, 14.0); if h.click { k.isle.agent = Some(o.key.clone()); k.isle.read_at.jump(0.0); } }
    if others.is_empty() { ui.p.round_line(x + 1.0, 49.0, 194.0, 124.0, 14.0, 1.5, SLATE_3); ui.p.text(x + 98.0, 104.0, "Other agents", STRONG.centre(), MIST); ui.p.text(x + 98.0, 122.0, "show up here", SMALL.centre(), MIST); }
    if ui.button(id("new"), "New session", x, 182.0, 196.0, 34.0, SLATE_3, FOAM, STRONG) { k.isle.new_agent = true; k.isle.trouble.clear(); }
}
/// Pick an agent, a folder and a task.
fn start(k: &mut Kelp, ui: &mut Ui, empty: bool) {
    let have: Vec<Agent> = Agent::ALL.into_iter().filter(|a| k.isle.has(*a)).collect(); ui.p.text(20.0, 64.0, if empty { "Start an agent here" } else { "New session" }, Style::new(Font::Sign, 22.0), FOAM);
    if have.is_empty() { ui.p.block(20.0, 84.0, "Kelp works with Claude Code, Codex, Gemini CLI and OpenCode. Install one of them and it shows up here.", BODY.wrap(380.0, 3, 19.0), MIST); if k.set.pebble { let (s, t, _) = k.act(ui, "agent", None, &sprites::WORK, 0); let size = ui.p.crisp(1.6); ui.p.pebble(s, 560.0, OPEN_H - 10.0, size, t); } return; }
    k.isle.which = k.isle.which.min(have.len() - 1); let mut x = 20.0; for (i, a) in have.iter().enumerate() { let w = ui.p.width(a.name(), STRONG) + 46.0; let one = id_n("which", i as u64); let on = i == k.isle.which; let h = ui.hit_as(one, Role::Radio, a.name(), "", Some(on), x, 82.0, w, 34.0); let f = ui.spring(one, 0, on as u8 as f32, SETTLE); ui.p.round(x, 82.0, w, 34.0, 11.0, SLATE_3.mix(FOAM, f)); ui.p.icon(brand(*a), x + 19.0, 99.0, 15.0, FOAM.mix(SLATE, f)); ui.p.text(x + 34.0, 99.0, a.name(), STRONG, FOAM.mix(SLATE, f)); ui.outline(h, x, 82.0, w, 34.0, 11.0); if h.click { k.isle.which = i; k.isle.trouble.clear(); } x += w + 6.0; }
    let name = if k.isle.folder.is_empty() { "Choose a folder".to_string() } else { short(&kelp_core::agents::folder_name(&k.isle.folder), 24) }; let w = ui.p.width(&name, STRONG) + 46.0; let h = ui.hit(id("folder"), Role::Button, &format!("Folder: {name}"), 20.0, 124.0, w, 34.0); let f = ui.spring(id("folder"), 0, h.hover as u8 as f32, SETTLE); ui.p.round(20.0, 124.0, w, 34.0, 11.0, SLATE_3.mix(FOG, 0.1 * f)); ui.p.icon(&icons::FOLDER_OPEN, 39.0, 141.0, 16.0, GOLD); ui.p.text(54.0, 141.0, &name, STRONG, FOAM); ui.outline(h, 20.0, 124.0, w, 34.0, 11.0);
    if h.click && !k.demo { k.hold = true; defer(|| { let f = sys::pick_folder(); crate::app::with(|k| { if let Some(f) = f { k.isle.folder = f; } k.hold = false; let t = kelp_ui::host::time(); k.open(crate::island::TAB_AGENTS, t); }); }); }
    let agent = have[k.isle.which]; let hint = if !k.isle.trouble.is_empty() { k.isle.trouble.clone() } else if acp::command(agent).is_some_and(|c| c.1) { "Uses the agent's official adapter, which npm downloads the first time.".into() } else { "It keeps its own rules, and asks you here before it acts.".into() }; ui.p.text(30.0 + w, 141.0, &hint, SMALL.max(630.0 - w), if k.isle.trouble.is_empty() { MIST } else { CORAL });
    let mut t = std::mem::take(&mut k.isle.task); let (_, go, _) = ui.field(id("task"), "Task", &mut t, "What should it do?", 20.0, 178.0, if empty { 408.0 } else { 440.0 }, 38.0, BODY, true); k.isle.task = t; let x = if empty { 436.0 } else { 468.0 }; let ready = !k.isle.task.trim().is_empty() && !k.isle.folder.is_empty();
    if (ui.button(id("run"), "Start", x, 178.0, 84.0, 38.0, if ready { GARIBALDI } else { SLATE_3 }, if ready { INK } else { MIST }, STRONG) || go) && !k.demo { if !ready { k.isle.trouble = if k.isle.folder.is_empty() { "Choose the folder it should work in." } else { "Write what it should do." }.into(); } else { let (f, t) = (k.isle.folder.clone(), k.isle.task.trim().to_string()); match k.start_agent(agent, &f, &t) { Ok(()) => { k.isle.task.clear(); k.isle.trouble.clear(); } Err(e) => k.isle.trouble = e } } }
    if empty { if ui.button(id("hooks"), "Use my terminal", x + 92.0, 178.0, 132.0, 38.0, SLATE_3, FOAM, STRONG) { k.shut(false); defer(|| prefs::open_at(prefs::AGENTS)); } } else if ui.button(id("back"), "Back", x + 92.0, 178.0, 100.0, 38.0, SLATE_3, FOAM, STRONG) { k.isle.new_agent = false; }
}

// ---------------------------------------------------------------- home
fn home(k: &mut Kelp, ui: &mut Ui) {
    let l = sys::local(); ui.p.round(20.0, 52.0, 196.0, 164.0, 16.0, SLATE_2); let s = Style::new(Font::Time, 46.0).track(-0.06); ui.p.text(34.0, 86.0, &if k.demo { "9:41".into() } else { l.clock() }, s, FOAM); ui.p.text(36.0, 118.0, &l.date(), BODY.max(170.0), MIST); ui.later(60.02 - l.s as f32);
    let ms = sys::now(); ui.p.round(36.0, 160.0, 3.0, 38.0, 2.0, GOLD); let (a, b) = match k.timers.main(ms) { Some(t) => { ui.later(1.0); (t.name.clone(), if t.kind == Kind::Stopwatch { format!("{} so far", clock(t.value(ms))) } else { format!("{} left", clock(t.value(ms) + 999)) }) } None => ("No timers".into(), "Start one".into()) }; ui.p.text(49.0, 170.0, &a, STRONG.max(150.0), FOAM); ui.p.text(49.0, 189.0, &b, SMALL, MIST); let h = ui.hit(id("home time"), Role::Button, &format!("{a}, {b}. Open timers"), 28.0, 152.0, 180.0, 54.0); ui.outline(h, 28.0, 152.0, 180.0, 54.0, 10.0); if h.click { k.isle.turn(TAB_TIME); }
    // Weather.
    let pic = ui.p.pic(key(if k.weather.as_ref().is_some_and(|w| w.night) { "sky night" } else { "sky" }), || kelp_ui::gfx::decode(if k.weather.as_ref().is_some_and(|w| w.night) { include_bytes!("../../../assets/scenes/night_cove.png") } else { include_bytes!("../../../assets/scenes/cover_low_tide.png") }, 960)); if let Some(p) = pic { ui.p.cover(&p, 228.0, 52.0, 196.0, 164.0, 16.0, 0.7); }
    match &k.weather { Some(w) => { let c = if w.night { FOAM } else { INK }; ui.p.text(244.0, 82.0, &format!("{:.0}°", w.temp), Style::new(Font::Sign, 38.0), c); ui.p.text(244.0, 112.0, &format!("{}, {:.0}° to {:.0}°", net::sky(w.code), w.low, w.high), STRONG.max(168.0), c); ui.p.text(244.0, 129.0, &k.set.city, SMALL.max(168.0), c); }
        None => { ui.p.text(244.0, 80.0, if k.set.weather { "Weather" } else { "No weather yet" }, Style::new(Font::Sign, 21.0), INK); if !k.set.weather { if ui.button(id("weather"), "Choose a place", 244.0, 170.0, 124.0, 32.0, INK, FOAM, STRONG) { k.shut(false); defer(|| prefs::open_at(0)); } } else { ui.p.text(244.0, 104.0, "Getting it now", STRONG, INK); } } }
    // To do.
    ui.p.round(436.0, 52.0, 224.0, 164.0, 16.0, SLATE_2); let n = k.todos.len(); let shown = 3; if ui.over(436.0, 52.0, 224.0, 120.0) && ui.i.wheel != 0.0 { k.isle.todo_at = (k.isle.todo_at as i32 - ui.i.wheel.signum() as i32).clamp(0, (n as i32 - shown).max(0)) as usize; } k.isle.todo_at = k.isle.todo_at.min(n.saturating_sub(shown as usize)); let mut gone = None; let mut ticked = None;
    for (i, t) in k.todos.iter().enumerate().skip(k.isle.todo_at).take(shown as usize) { let y = 74.0 + (i - k.isle.todo_at) as f32 * 34.0; let one = key(("todo", &t.text, i)); let h = ui.hit_as(one, Role::Check, &t.text, "", Some(t.done), 442.0, y - 16.0, 186.0, 32.0); let over = ui.over(442.0, y - 16.0, 212.0, 32.0); let f = ui.spring(one, 0, over as u8 as f32, SETTLE); ui.p.round(442.0, y - 16.0, 212.0, 32.0, 11.0, SLATE_3.a(f)); ui.tick(one, 462.0, y, t.done); ui.p.text(482.0, y, &t.text, STRONG.max(if over { 144.0 } else { 166.0 }).strike(t.done), if t.done { MIST } else { FOAM }); ui.outline(h, 442.0, y - 16.0, 212.0, 32.0, 11.0); if h.click { ticked = Some(i); } if over && ui.icon_button(key(("untodo", i)), &icons::X, &format!("Remove {}", t.text), 640.0, y, 10.0, 24.0, MIST, false) { gone = Some(i); } }
    if n == 0 { ui.p.text(548.0, 100.0, "All clear", Style::new(Font::Sign, 18.0).centre(), FOAM); ui.p.text(548.0, 123.0, "Add something to do below", SMALL.centre(), MIST); }
    if let Some(i) = ticked { let d = !k.todos[i].done; k.todos[i].done = d; k.todos[i].day = l.day(); k.save_todos(); if d && k.todos.iter().all(|t| t.done) { k.isle.bubbles(548.0, 14); } } if let Some(i) = gone { k.todos.remove(i); k.save_todos(); }
    let mut t = std::mem::take(&mut k.isle.todo); let (_, go, _) = ui.field(id("todo"), "Add something to do", &mut t, "Add something", 444.0, 174.0, 208.0, 34.0, BODY, true); if go && !t.trim().is_empty() { k.todos.insert(0, Todo { text: short(&t, 120), done: false, day: 0 }); k.isle.todo_at = 0; t.clear(); k.save_todos(); } k.isle.todo = t;
}
