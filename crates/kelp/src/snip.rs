//! Screenshots. The screen freezes, then you drag over a part of it, click a window, or press Enter for all of it.
use crate::{app::{with, Kelp, ISLAND}, bus::{Bus, Event}, clip, sys};
use kelp_core::pouch::{Item, Kind};
use kelp_ui::{gfx::{key, save_png}, host::{self, defer, Name, Spec}, theme::*, ui::{id, Cursor, Role}, Font, Key, Pixels, Style, Ui};
use windows::Win32::{Foundation::*, Graphics::{Dwm::*, Gdi::*}, UI::WindowsAndMessaging::*};

pub const SNIP: Name = "snip";
#[derive(Default)]
pub struct Snip { px: Option<Pixels>, id: u64, windows: Vec<(i32, i32, i32, i32)>, from: Option<(f32, f32)>, corner: (i32, i32) }

/// A copy of one part of the screen.
pub fn grab(r: RECT) -> Option<Pixels> {
    unsafe {
        let (w, h) = (r.right - r.left, r.bottom - r.top); if w <= 0 || h <= 0 { return None; } let s = GetDC(None); let m = CreateCompatibleDC(Some(s)); let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut(); let Ok(b) = CreateDIBSection(Some(m), &bi, DIB_RGB_COLORS, &mut bits, None, 0) else { let _ = DeleteDC(m); ReleaseDC(None, s); return None }; let old = SelectObject(m, b.into()); let ok = BitBlt(m, 0, 0, w, h, Some(s), r.left, r.top, SRCCOPY | CAPTUREBLT).is_ok(); let _ = GdiFlush();
        let mut px = Pixels::new(w as u32, h as u32); let n = px.data.len(); if ok { px.data.copy_from_slice(std::slice::from_raw_parts(bits as *const u8, n)); for p in px.data.chunks_exact_mut(4) { p[3] = 255; } } SelectObject(m, old); let _ = DeleteObject(b.into()); let _ = DeleteDC(m); ReleaseDC(None, s);
        // A hidden desktop has nothing to copy, so tests get a pattern.
        if !ok && sys::hands_off() { for y in 0..h as u32 { for x in 0..w as u32 { px.set(x, y, FOREST.mix(GOLD, ((x / 60 + y / 60) % 4) as f32 / 4.0)); } } return Some(px); } ok.then_some(px)
    }
}
/// The windows on one screen, front to back, without the invisible ones Windows keeps around.
fn windows(on: RECT) -> Vec<(i32, i32, i32, i32)> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> windows::core::BOOL {
        let v = &mut *(l.0 as *mut Vec<RECT>); let mut gone = 0u32; let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut gone as *mut _ as _, 4); if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || gone != 0 || GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 != 0 { return true.into(); }
        let mut r = RECT::default(); if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, size_of::<RECT>() as u32).is_ok() && r.right - r.left > 60 && r.bottom - r.top > 40 { v.push(r); } true.into()
    }
    let mut v: Vec<RECT> = vec![]; unsafe { let _ = EnumWindows(Some(each), LPARAM(&mut v as *mut _ as isize)); }
    v.into_iter().map(|r| (r.left.max(on.left), r.top.max(on.top), r.right.min(on.right), r.bottom.min(on.bottom))).filter(|r| r.2 - r.0 > 40 && r.3 - r.1 > 40).map(|r| (r.0 - on.left, r.1 - on.top, r.2 - on.left, r.3 - on.top)).collect()
}
/// Steps aside, takes the picture, and comes back. `all` skips the choosing.
pub fn start(all: bool) {
    if host::hwnd(SNIP).is_some() { return; } with(|k| k.shut(false)); host::show(ISLAND, false); unsafe { for _ in 0..3 { let _ = DwmFlush(); } }
    let (x, y) = sys::pointer(); let (r, k) = host::screen_at(x, y); let px = grab(r); let list = windows(r); host::show(ISLAND, true); let Some(px) = px else { return with(|k| k.trouble("The screen could not be copied")) };
    if all { return with(|k| keep(k, px, false)); }
    let (w, h) = (px.w as f32 / k, px.h as f32 / k); with(|k| { k.snip = Snip { px: Some(px), id: k.fresh(), windows: list, from: None, corner: (r.left, r.top) }; });
    host::open(SNIP, Spec { title: "Kelp screenshot", w, h, layered: false, origin: (r.left, r.top), scale: k, caption: 0.0, cover: true }, true);
}
/// Saves a picture to the Pouch, the clipboard and the Pictures folder, away from the window's own thread.
pub fn keep(k: &mut Kelp, px: Pixels, photo: bool) { let (bus, file) = (k.bus.clone(), k.set.save_captures.then(|| name(photo))); std::thread::spawn(move || { unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); } store(&bus, px, file, photo); }); }
fn store(bus: &Bus, px: Pixels, file: Option<std::path::PathBuf>, photo: bool) {
    let r = (|| { let tmp = file.clone().unwrap_or_else(|| sys::home().join("clips").join("capture.tmp.png")); std::fs::create_dir_all(tmp.parent()?).ok()?; save_png(&px, &tmp.to_string_lossy()).ok()?; let png = std::fs::read(&tmp).ok()?; if file.is_none() { let _ = std::fs::remove_file(&tmp); }
        Some((clip::picture(Item { kind: Kind::Image, ..Default::default() }, &png)?, file.map(|f| f.to_string_lossy().into_owned()))) })(); bus.send(Event::Captured(r, photo));
}
fn name(photo: bool) -> std::path::PathBuf { let l = sys::local(); sys::pictures().join(format!("{} {}-{:02}-{:02} {:02}.{:02}.{:02}.{:03}.png", if photo { "Photo" } else { "Screenshot" }, l.y, l.mo, l.d, l.h, l.m, l.s, l.ms)) }

impl Kelp {
    pub fn snip_frame(&mut self, ui: &mut Ui) {
        let Some(px) = &self.snip.px else { return }; let (k, w, h) = (ui.p.scale, px.w as f32 / ui.p.scale, px.h as f32 / ui.p.scale); if let Some(p) = ui.p.pic(key(("snip", self.snip.id)), || Some(px.clone())) { ui.p.image(&p, (0.0, 0.0, p.w, p.h), (0.0, 0.0, w, h), true); }
        let hit = ui.hit(id("screen"), Role::Button, "Drag over the part you want, click a window, or press Enter for the whole screen. Escape cancels", 0.0, 0.0, w, h); ui.cursor = Cursor::Cross; let m = ui.i.mouse.unwrap_or((-1.0, -1.0));
        if hit.pressed { self.snip.from = Some(m); } let pulled = self.snip.from.filter(|f| (f.0 - m.0).hypot(f.1 - m.1) > 5.0);
        let part = if let Some(f) = pulled { Some((f.0.min(m.0).max(0.0), f.1.min(m.1).max(0.0), f.0.max(m.0).min(w), f.1.max(m.1).min(h))) } else { self.snip.windows.iter().map(|r| (r.0 as f32 / k, r.1 as f32 / k, r.2 as f32 / k, r.3 as f32 / k)).find(|r| m.0 >= r.0 && m.1 >= r.1 && m.0 < r.2 && m.1 < r.3) };
        let dim = SLATE.a(0.5); if let Some((a, b, c, d)) = part {
            for (x, y, w, h) in [(0.0, 0.0, w, b), (0.0, d, w, h - d), (0.0, b, a, d - b), (c, b, w - c, d - b)] { ui.p.rect(x, y, w, h, dim); } ui.p.round_line(a, b, c - a, d - b, if pulled.is_some() { 0.0 } else { 8.0 }, 2.0, GOLD);
            let t = format!("{} × {}", ((c - a) * k) as i32, ((d - b) * k) as i32); let s = Style::new(Font::Time, 12.0); let tw = ui.p.width(&t, s) + 18.0; let ty = if d + 34.0 < h { d + 8.0 } else { d - 34.0 }; let tx = (c - tw).max(4.0); ui.p.round(tx, ty, tw, 26.0, 9.0, SLATE); ui.p.text(tx + 9.0, ty + 13.0, &t, s, FOAM);
        } else { ui.p.rect(0.0, 0.0, w, h, dim); }
        if pulled.is_none() { let t = "Drag over a part, click a window, or press Enter for everything"; let s = Style::new(Font::Bold, 14.0); let tw = ui.p.width(t, s) + 40.0; ui.p.round((w - tw) / 2.0, h - 92.0, tw, 44.0, 16.0, SLATE); ui.p.text(w / 2.0, h - 70.0, t, s.centre(), FOAM); }
        let whole = ui.i.key(Key::Enter) || ui.i.key(Key::Space); if ui.i.key(Key::Escape) || ui.i.right { return self.snip_done(None); } if whole { return self.snip_done(Some((0, 0, px.w, px.h))); }
        if ui.i.released && self.snip.from.is_some() { match part { Some((a, b, c, d)) if (c - a) * k >= 4.0 && (d - b) * k >= 4.0 => { let (x, y) = ((a * k).round() as u32, (b * k).round() as u32); self.snip_done(Some((x, y, (c * k).round() as u32 - x, (d * k).round() as u32 - y))); } _ => self.snip.from = None } }
    }
    fn snip_done(&mut self, part: Option<(u32, u32, u32, u32)>) { let s = std::mem::take(&mut self.snip); let _ = s.corner; if let (Some(px), Some((x, y, w, h))) = (s.px, part) { let px = px.crop(x, y, w, h); keep(self, px, false); } defer(|| host::close(SNIP)); }
}
