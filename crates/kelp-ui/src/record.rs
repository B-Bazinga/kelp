//! The record player and its three visualizers, ported from design/prototype/record.js.
use crate::{gfx::{key, Painter, Pic, Pixels}, theme::*};
use kelp_core::spring::{clamp01, mix, Feel, Spring, DRIFT, SETTLE, SURFACE};
use std::f32::consts::{PI, TAU};

pub struct Record { pub angle: f32, pub rate: Spring, pub arm: Spring, pub lift: Spring, pub swap: Spring, pub held: bool }
impl Default for Record { fn default() -> Self { Record { angle: 0.0, rate: Spring::new(0.0, DRIFT), arm: Spring::new(0.0, SURFACE), lift: Spring::new(1.0, SETTLE), swap: Spring::new(0.0, SURFACE), held: false } } }
/// Radians per second at full speed: 33 and a third turns a minute.
pub const SPEED: f32 = 200.0 * PI / 180.0;

impl Record {
    pub fn step(&mut self, dt: f32, playing: bool) {
        if !self.held { self.rate.aim(playing as u8 as f32).step(dt); self.angle = (self.angle + self.rate.x * dt * SPEED) % TAU; }
        self.arm.step(dt); self.lift.aim(!playing as u8 as f32).step(dt); self.swap.step(dt);
    }
    pub fn moving(&self) -> bool { !(self.rate.still() && self.arm.still() && self.lift.still() && self.swap.still()) || self.held }
    pub fn draw(&self, p: &mut Painter, cover: Option<&Pic>, x: f32, y: f32, size: f32, arm: f32, level: f32) {
        let (r, big) = (size / 2.0, size > 60.0); let lr = r * mix(0.62, 0.39, clamp01((size - 40.0) / 50.0));
        // The pressing is drawn for three sizes only, so a growing record does not redraw its grooves every frame.
        let want = if size > 260.0 { 320 } else if size > 60.0 { 136 } else { 27 }; let px = (want as f32 * p.scale).round() as u32;
        let (Some(plate), Some(sheen)) = (p.pic(key(("plate", px)), || Some(plate(px, want > 60))), p.pic(key("sheen"), || Some(sheen(300)))) else { return };
        p.save(); p.translate(x, y); p.image(&plate, (0.0, 0.0, plate.w, plate.h), (-r, -r, size, size), false);
        p.save(); p.rotate(self.angle);
        match cover { Some(c) => p.disc(c, lr), None => { p.dot(0.0, 0.0, lr, FOREST_2); p.dot(lr * 0.5, 0.0, lr * 0.16, GOLD); } }
        if big { p.rect(r * 0.46, -0.7, r * 0.1, 1.2, FOAM.a(0.5)); } // a scuff, so the spin is easy to see
        p.restore();
        if big {
            p.circle(0.0, 0.0, lr, 1.5, SLATE.a(0.55));
            // Light stays put while the record turns under it.
            p.save(); p.fade((0.13 + level * 0.1) / 0.25); p.image(&sheen, (0.0, 0.0, 300.0, 300.0), (-r, -r, size, size), false); p.restore();
            p.dot(0.0, 0.0, 3.2 * (size / 136.0).min(1.6), SLATE); if arm > 0.01 { self.tonearm(p, r, arm); }
        }
        p.restore();
    }
    fn tonearm(&self, p: &mut Painter, r: f32, a: f32) {
        let (px, py, len, up) = (r * 1.04, -r * 0.78, r * 1.28, self.lift.x);
        // Resting beside the record, then from the first groove towards the label as the song plays.
        let ang = mix(mix(1.94, 2.28, clamp01(self.arm.x)), 1.66, up.clamp(-0.2, 1.2));
        p.save(); p.fade(a); p.translate(px, py);
        for shade in [true, false] {
            p.save(); if shade { p.translate(1.0 + up * 2.0, 3.0 + up * 5.0); p.fade(0.45); } p.rotate(ang);
            let c = |c: Colour| if shade { Colour::hex(0) } else { c }; let w = (r * 0.028).max(2.6);
            p.stroke(&[(-r * 0.17, 0.0), (len * 0.8, 0.0), (len * 0.93, r * 0.07)], w, c(FOG));
            p.save(); p.translate(len * 0.95, r * 0.085); p.rotate(0.4); p.round(-r * 0.04, -r * 0.055, r * 0.17, r * 0.11, 2.0, c(GOLD)); p.restore();
            p.round(-r * 0.28, -r * 0.07, r * 0.15, r * 0.14, 3.0, c(MIST)); p.restore();
        }
        p.dot(0.0, 0.0, r * 0.11, SLATE_3); p.dot(0.0, 0.0, r * 0.05, FOG); p.restore();
    }
}

fn plate(n: u32, grooves: bool) -> Pixels {
    let mut o = Pixels::new(n, n); let r = n as f32 / 2.0; let base = Colour::hex(0x0B0F0E); let shine = Colour::hex(0xBED7CD); let gap = (r * 0.0132).max(2.1);
    for y in 0..n { for x in 0..n {
        let d = ((x as f32 + 0.5 - r).powi(2) + (y as f32 + 0.5 - r).powi(2)).sqrt(); let a = clamp01(r - d); if a <= 0.0 { continue; }
        let mut c = base; let q = d / r;
        if grooves && (0.43..0.965).contains(&q) {
            if [0.56, 0.71, 0.84].iter().any(|b| (q - b).abs() < 0.011) { c = Colour::hex(0); }
            else { let g = (d - r * 0.43) / gap; let one = (g as u32).wrapping_mul(2_654_435_761) >> 24; c = c.mix(shine, (0.045 + one as f32 / 255.0 * 0.09) * (1.0 - (g.fract() - 0.5).abs() * 1.7)); }
        }
        c = c.mix(Colour::hex(0xC8E1D7), 0.28 * clamp01(1.2 - (d - (r - 1.3)).abs())); o.set(x, y, c.a(a));
    } }
    o
}
fn sheen(n: u32) -> Pixels {
    const STOPS: [(f32, f32); 7] = [(0.0, 0.0), (0.06, 0.25), (0.13, 0.0), (0.48, 0.0), (0.56, 0.2), (0.64, 0.0), (1.0, 0.0)];
    let mut o = Pixels::new(n, n); let r = n as f32 / 2.0;
    for y in 0..n { for x in 0..n {
        let (dx, dy) = (x as f32 + 0.5 - r, y as f32 + 0.5 - r); let d = (dx * dx + dy * dy).sqrt(); let m = clamp01(r - 1.5 - d) * clamp01(d - r * 0.4); if m <= 0.0 { continue; }
        let a = (dy.atan2(dx) + 0.9).rem_euclid(TAU) / TAU; let i = STOPS.iter().rposition(|s| s.0 <= a).unwrap().min(5); let (p, q) = (STOPS[i], STOPS[i + 1]);
        o.set(x, y, FOG.a(m * mix(p.1, q.1, (a - p.0) / (q.0 - p.0))));
    } }
    o
}

/// Ring: the sound thrown off the rim of the record.
pub fn ring(p: &mut Painter, x: f32, y: f32, r: f32, b: &[f32], c: Colour, alpha: f32) {
    const N: usize = 88;
    for i in 0..N {
        let m = if i < N / 2 { i } else { N - 1 - i }; let v = b.get(m * b.len() / (N / 2)).copied().unwrap_or(0.0); let (s, k) = (i as f32 / N as f32 * TAU + PI / 2.0).sin_cos();
        let (r0, r1) = (r * 1.07, r * 1.07 + r * 0.025 + v * r * 0.34); p.line((x + k * r0, y + s * r0), (x + k * r1, y + s * r1), (r * 0.026).max(1.4), c.a(alpha * (0.35 + v * 0.65)));
    }
}

/// Tide: the whole panel fills, and each band pushes up its stretch of water.
pub fn tide(p: &mut Painter, w: f32, h: f32, b: &[f32], t: f64, c: Colour, alpha: f32) {
    let t = (t % 10_000.0) as f32; let lift = b.iter().sum::<f32>() / b.len() as f32;
    for (k, (fill, up, gain, ph)) in [(FOREST, 26.0, 0.7, 0.0), (FOREST_2, 12.0, 1.0, 1.9)].into_iter().enumerate() {
        let mut top: Vec<(f32, f32)> = vec![]; let mut x = -24.0;
        while x <= w + 24.0 {
            let u = clamp01(x / w) * (b.len() - 1) as f32; let i = u as usize; let f = u - i as f32; let s = f * f * (3.0 - 2.0 * f); let v = mix(b[i], b[(i + 1).min(b.len() - 1)], s);
            top.push((x, h - up - lift * 26.0 - v * 62.0 * gain - (x * 0.018 + t * 1.6 + ph).sin() * 4.0)); x += 6.0;
        }
        let mut all = top.clone(); all.push((w + 24.0, h + 8.0)); all.push((-24.0, h + 8.0)); p.poly(&all, fill.a(alpha)); if k == 1 { p.stroke(&top, 2.0, c.a(alpha)); }
    }
}

/// Kelp: a blade per band. Loud bands stand tall, quiet ones drift.
#[derive(Default)]
pub struct Forest { tall: Vec<Spring> }
impl Forest {
    /// `gap` is where the buttons sit: centre and half width to keep clear.
    pub fn draw(&mut self, p: &mut Painter, w: f32, h: f32, b: &[f32], t: f64, dt: f32, c: Colour, gap: (f32, f32), alpha: f32) {
        let t = (t % 10_000.0) as f32; self.tall.resize(b.len(), Spring::new(0.0, Feel { k: 130.0, z: 0.55 })); let reach = h / 236.0;
        for (i, s) in self.tall.iter_mut().enumerate() {
            s.aim(b[i]).step(dt); let i = i as f32; let x0 = (i + 0.5) / b.len() as f32 * w; let clear = clamp01(((x0 - gap.0).abs() - gap.1) / 60.0);
            let tall = (14.0 + s.x.max(0.0) * mix(16.0, 122.0, clear) + clear * 8.0) * reach; let seg = ((tall / 11.0).round() as i32).max(3); let back = i as i32 % 2 == 1;
            let (stem, leaf) = if back { (FOREST_2, FOREST_2.mix(MINT, 0.12)) } else { (Colour::hex(0x8E7220), if i as i32 % 3 != 0 { c } else { c.mix(SLATE, 0.18) }) }; let a = alpha * if back { 0.85 } else { 1.0 };
            let mut stalk = vec![(x0, h + 2.0)];
            for k in 1..=seg { let u = k as f32 / seg as f32; stalk.push((x0 + (t * 1.5 + i * 0.8 + u * 2.4).sin() * 8.0 * u * (1.0 + s.x), h - tall * u)); }
            p.stroke(&stalk, 2.0, stem.a(a));
            for (k, (nx, ny)) in stalk.iter().enumerate().skip(1) {
                let (kf, u) = (k as f32, k as f32 / seg as f32); let side = if k % 2 == 1 { 1.0 } else { -1.0 }; let ang = -PI / 2.0 + side * (0.95 - u * 0.5) + (t * 2.0 + i + kf).sin() * 0.14; let l = 13.0 * (1.1 - u * 0.5) * reach.max(0.6);
                p.save(); p.translate(*nx, *ny); p.rotate(ang); p.oval(l / 2.0, 0.0, l / 2.0, 2.5, leaf.a(a)); p.restore();
            }
        }
    }
    pub fn moving(&self) -> bool { self.tall.iter().any(|s| !s.still()) }
}
