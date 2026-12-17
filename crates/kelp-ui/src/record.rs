//! Music, drawn: a sleeve with its record, and three pictures of the sound.
use crate::{gfx::{decode, key, Painter, Pic, Pixels}, sprites, theme::*};
use kelp_core::spring::{clamp01, mix, Feel, Spring, DRIFT, SURFACE};
use std::f32::consts::{PI, TAU};

/// `out` is how far the record has slid from its sleeve.
pub struct Record { pub angle: f32, pub rate: Spring, pub out: Spring, pub held: bool }
impl Default for Record { fn default() -> Self { Record { angle: 0.0, rate: Spring::new(0.0, DRIFT), out: Spring::new(0.0, SURFACE), held: false } } }
/// Radians per second at full speed: 33 and a third turns a minute.
pub const SPEED: f32 = 200.0 * PI / 180.0;
/// How far the middle of the record moves when it is fully out, as a share of the sleeve.
pub const SLIDE: f32 = 0.46;

impl Record {
    pub fn step(&mut self, dt: f32, playing: bool) { if !self.held { self.rate.aim(playing as u8 as f32).step(dt); self.angle = (self.angle + self.rate.x * dt * SPEED) % TAU; } self.out.step(dt); }
    pub fn moving(&self) -> bool { !(self.rate.still() && self.out.still()) || self.held }
    pub fn draw(&self, p: &mut Painter, cover: Option<&Pic>, x: f32, y: f32, size: f32) { self.pressed(p, cover, x, y, size, None); }
    /// The same, pressed in a colour of its own.
    pub fn pressed(&self, p: &mut Painter, cover: Option<&Pic>, x: f32, y: f32, size: f32, wax: Option<Colour>) {
        let r = size / 2.0; let px = (size * p.scale).ceil().min(340.0) as u32;
        let (Some(disc), Some(light)) = (p.pic(key(("disc", px)), || decode(sprites::DISC, px)), p.pic(key("light"), || decode(sprites::LIGHT, 170))) else { return };
        p.save(); p.translate(x, y); p.save(); p.rotate(self.angle); p.disc(&disc, r); if let Some(c) = wax { p.circle(0.0, 0.0, r * 0.665, r * 0.61, c.a(0.12)); p.circle(0.0, 0.0, r * 0.975, r * 0.03, c.a(0.35)); p.circle(0.0, 0.0, r * 0.40, r * 0.05, c.a(0.5)); }
        match cover { Some(c) => p.disc(c, r * 0.35), None => { p.dot(0.0, 0.0, r * 0.35, FOREST_2); p.dot(r * 0.2, 0.0, r * 0.06, GOLD); } }
        p.restore(); p.circle(0.0, 0.0, r * 0.35, 1.0, Colour::hex(0).a(0.5));
        // The lamp stays where it is while the record turns under it.
        p.image(&light, (0.0, 0.0, light.w, light.h), (-r, -r, size, size), false); p.dot(0.0, 0.0, (r * 0.04).max(1.5), SLATE); p.restore();
    }
}

/// The arm that plays the record. `(x, y)` is the middle of a record of radius `r`, `q` how far from there the needle rests.
pub fn arm(p: &mut Painter, x: f32, y: f32, r: f32, q: f32, lift: f32, c: Colour) {
    let (px, py) = (x + r * 1.07, y - r * 1.0); let len = r * 1.27; let d = (px - x).hypot(py - y); let a = (y - py).atan2(x - px) - ((d * d + len * len - q * q) / (2.0 * d * len)).clamp(-1.0, 1.0).acos(); let (s, k) = a.sin_cos(); let at = |u: f32, side: f32| (px + k * u - s * side, py + s * u + k * side); let dark = Colour::hex(0);
    let (bend, tip) = (at(len * 0.80, 0.0), at(len, r * 0.055)); let shade = |q: (f32, f32)| (q.0 + 1.5 + lift * 2.0, q.1 + 2.5 + lift * 3.0); p.line(shade(at(0.0, 0.0)), shade(bend), 3.0, dark.a(0.32)); p.line(shade(bend), shade(tip), 4.0, dark.a(0.32));
    p.line(at(-r * 0.16, 0.0), at(-r * 0.05, 0.0), r * 0.13, MIST.mix(SLATE, 0.45)); p.line(at(0.0, 0.0), bend, 2.6, MIST.mix(FOAM, 0.35)); p.line(at(2.0, 0.6), at(len * 0.78, 0.6), 0.8, FOAM); p.line(bend, tip, 3.0, MIST.mix(FOAM, 0.35)); p.line(at(len * 0.90, r * 0.028), tip, r * 0.085, c);
    p.dot(px, py, r * 0.105, SLATE_3.mix(MIST, 0.35)); p.dot(px, py, r * 0.065, FOAM.mix(MIST, 0.3)); p.dot(px, py, r * 0.025, SLATE);
}

/// Ring: the sound thrown off the rim of the record, on the side that shows.
pub fn ring(p: &mut Painter, x: f32, y: f32, r: f32, b: &[f32], c: Colour, alpha: f32) {
    const N: i32 = 22;
    for i in -N..=N {
        let m = i.unsigned_abs() as usize; let v = b.get(m * 30 / N as usize).copied().unwrap_or(0.0); let edge = 1.0 - (m as f32 / N as f32).powi(4); let (s, k) = (i as f32 / N as f32 * 1.36).sin_cos();
        let (r0, r1) = (r + 4.0, r + 5.0 + v * r * 0.26 * edge); p.line((x + k * r0, y + s * r0), (x + k * r1, y + s * r1), (r * 0.032).max(1.6), c.a(alpha * edge * (0.25 + v * 0.75)));
    }
}

/// Tide: two swells in the colour of the cover, pushed up by the music.
pub fn tide(p: &mut Painter, w: f32, h: f32, b: &[f32], t: f64, c: Colour, alpha: f32) {
    let t = (t % 10_000.0) as f32; const N: usize = 11;
    for (gain, a, ph, speed, back) in [(0.22, 0.20, 2.1, 0.9, true), (0.31, 0.26, 0.0, 1.3, false)] {
        let at = |i: usize| { let k = if back { N - i } else { i }; let e = (b[(k * 2 + 1).min(b.len() - 1)] + b[(k * 2 + 2).min(b.len() - 1)]) / 2.0; h - 13.0 - e * h * gain - (t * speed + i as f32 * 0.8 + ph).sin() * 3.6 };
        let mut pts = vec![(0.0, h + 2.0)]; let mut x = 0.0;
        while x <= w + 5.0 { let u = clamp01(x / w) * N as f32; let i = (u as usize).min(N - 1); let f = u - i as f32; let s = f * f * (3.0 - 2.0 * f); pts.push((x, mix(at(i), at(i + 1), s))); x += 6.0; }
        pts.push((x, h + 2.0)); p.poly(&pts, c.a(alpha * a));
    }
}

/// Kelp: painted plants that stand up and sway with their own band of the sound, bent in whole pixels.
#[derive(Default)]
pub struct Forest { tall: Vec<Spring>, plants: Vec<Pixels>, out: Pixels, drawn: f64, id: u64 }
impl Forest {
    /// `clear` is where the buttons are, as a middle and half a width. Plants stay low there.
    pub fn draw(&mut self, p: &mut Painter, w: f32, h: f32, b: &[f32], t: f64, dt: f32, clear: (f32, f32), alpha: f32) {
        if self.plants.is_empty() { self.plants = sprites::KELP.iter().filter_map(|k| decode(k, 512)).collect(); if self.plants.len() < 3 { self.plants.clear(); return; } self.id = key(("grove", w as u32, h as u32)); }
        let g = (h / 236.0 * p.scale).round().max(1.0) / p.scale; let (gw, gh) = ((w / g).ceil() as u32, (h * 0.62 / g) as u32); const STEP: f32 = 34.0; let n = (gw as f32 / STEP) as usize + 2;
        self.tall.resize(n, Spring::new(0.0, Feel { k: 90.0, z: 0.6 })); for (i, s) in self.tall.iter_mut().enumerate() { s.aim(b[(i * 24 / n + 1).min(b.len() - 1)]).step(dt); }
        // Pixel art moves at its own pace: thirty times a second is plenty.
        let fresh = self.out.w != gw || self.out.h != gh; if fresh || t - self.drawn >= 0.03 || t < self.drawn {
            self.drawn = t; if fresh { self.out = Pixels::new(gw, gh); } else { self.out.data.fill(0); } let t = (t % 10_000.0) as f32;
            for front in [false, true] { for i in (0..n).filter(|i| (i % 2 == 0) == front) {
                let q = &self.plants[(i * 7 + i / 3) % 3]; let v = clamp01(self.tall[i].x); let seed = (i * 37 % 11) as f32; let u = i as f32 * STEP / gw as f32; let clear = clamp01(((u - clear.0).abs() - clear.1) / 0.06);
                let show = q.h as f32 * (0.13 + (0.12 + 0.66 * v) * mix(0.22, 1.0, clear) + if front { 0.0 } else { 0.08 }); let x0 = i as f32 * STEP - q.w as f32 / 2.0 + seed * 1.6 - 8.0; let shade = if front { 190u32 } else { 84 };
                for row in 0..(show as u32).min(q.h).min(gh) {
                    let u = 1.0 - row as f32 / q.h as f32; let dx = (x0 + (t * 1.15 + seed - u * 1.9).sin() * (4.0 + v * 12.0) * u * u).round() as i32; let y = gh - (show as u32).min(gh) + row;
                    for x in 0..q.w { let j = ((row * q.w + x) * 4) as usize; if q.data[j + 3] < 128 { continue; } let to = dx + x as i32; if to < 0 || to >= gw as i32 { continue; } let o = ((y * gw + to as u32) * 4) as usize; for c in 0..3 { self.out.data[o + c] = (q.data[j + c] as u32 * shade >> 8) as u8; } self.out.data[o + 3] = 255; }
                }
            } }
            if fresh { p.forget(self.id); } else if let Some(pic) = p.pic(self.id, || None) { p.replace(&pic, &self.out); }
        }
        let Some(pic) = p.pic(self.id, || Some(self.out.clone())) else { return }; p.save(); p.fade(alpha); p.image(&pic, (0.0, 0.0, gw as f32, gh as f32), (0.0, h - gh as f32 * g, gw as f32 * g, gh as f32 * g), true); p.restore();
    }
}
