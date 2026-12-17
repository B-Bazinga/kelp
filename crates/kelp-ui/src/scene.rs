//! A living pixel scene: the painted cove, with water that moves, light that breathes, fish and bubbles.
//! Everything happens on the 960 by 540 grid in whole pixels. Ported from design/prototype/scene.js.
use crate::{gfx::{decode, key, Painter, Pixels}, sprites, theme::*};
use kelp_core::spring::{clamp01, Spring, DRIFT};
const W: i32 = 960;
const H: i32 = 540;
const LINE: i32 = 310;

struct Fish { x: f32, y: f32, v: f32, p: f32 }
struct Bubble { x: f32, y: f32, p: f32, s: i32 }
pub struct Scene { day: Pixels, dark: Pixels, bg: Pixels, out: Pixels, fishes: Pixels, t: f32, pub night: Spring, mixed: f32, fish: Vec<Fish>, bub: Vec<Bubble>, seed: u32 }

impl Scene {
    pub fn new(night: bool) -> Option<Scene> {
        let day = decode(include_bytes!("../../../assets/scenes/cove_clear.png"), 960)?; let dark = decode(include_bytes!("../../../assets/scenes/night_cove.png"), 960)?; let n = night as u8 as f32;
        if day.data.len() != (W * H * 4) as usize || dark.data.len() != day.data.len() { return None; }
        let fish = (0..5).map(|i| Fish { x: (i * 274 % 960) as f32, y: (LINE + 48 + i * 94 % 140) as f32, v: if i % 2 == 1 { -2.0 } else { 2.0 } * (7 + i * 5 % 9) as f32, p: i as f32 * 1.7 }).collect();
        Some(Scene { bg: day.clone(), out: day.clone(), day, dark, fishes: decode(sprites::BIGFISH.png, 4096)?, t: 0.0, night: Spring::new(n, DRIFT), mixed: -1.0, fish, bub: vec![], seed: 9 })
    }
    fn rnd(&mut self) -> f32 { self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345); ((self.seed >> 8) & 0xFFFF) as f32 / 65_536.0 }
    fn dot(&mut self, x: i32, y: i32, c: Colour, a: f32) {
        if x < 0 || y < 0 || x >= W || y >= H { return; } let i = ((y * W + x) * 4) as usize;
        for (k, v) in [c.b, c.g, c.r].into_iter().enumerate() { let o = self.out.data[i + k] as f32; self.out.data[i + k] = (o + (v * 255.0 - o) * a) as u8; }
    }
    /// Shifts part of a row sideways.
    fn slide(&mut self, y: i32, x: i32, w: i32, s: i32) { let (a, b) = ((x + s).max(0).max(x.min(x + s)), (x + s + w).min(W)); if b <= a { return; } let from = ((y * W + a - s) * 4) as usize; let to = ((y * W + a) * 4) as usize; let n = ((b - a) * 4) as usize; self.out.data[to..to + n].copy_from_slice(&self.bg.data[from..from + n]); }

    pub fn step(&mut self, dt: f32, still: bool) {
        if still { let to = self.night.to; self.night.jump(to); } let n = clamp01(self.night.step(dt)); if !still { self.t += dt; } let t = self.t;
        if n != self.mixed { self.mixed = n; let k = (n * 256.0) as u32; for ((o, a), b) in self.bg.data.iter_mut().zip(&self.day.data).zip(&self.dark.data) { *o = ((*a as u32 * (256 - k) + *b as u32 * k) >> 8) as u8; } }
        self.out.data.copy_from_slice(&self.bg.data);
        // Surface band: rows slide sideways by whole pixels, more towards the viewer.
        for y in LINE - 52..LINE + 10 { let d = (y - LINE + 52) as f32 / 62.0; let s = ((t * (1.0 + d * 0.5) + (y / 2) as f32 * 0.55).sin() * (2.0 + d * 3.6)).round() as i32; if s != 0 { self.slide(y, 0, W, s); } }
        // Kelp: columns below the surface sway, the edges more than the middle.
        for y in (LINE + 12..H - 24).step_by(2) { let d = 1.0 - (y - LINE) as f32 / (H - LINE) as f32; let s = ((t * 0.8 + y as f32 * 0.0225).sin() * 4.8 * d).round() as i32; if s != 0 { for r in [y, y + 1] { self.slide(r, 0, 300, s); self.slide(r, 660, 300, -s); } } }
        for i in 0..4 { let a = 0.035 + 0.035 * (t * 0.6 + i as f32 * 1.9).sin(); let x = 260 + i * 124; for y in 4..184 { let k = (y - 4) as f32 / 180.0; for q in x + (68.0 * k) as i32..x + 40 + (92.0 * k) as i32 { self.dot(q, LINE + y, FOG, a); } } }
        let (fw, fh) = (sprites::BIGFISH.w as i32, sprites::BIGFISH.h as i32);
        for i in 0..self.fish.len() {
            let f = &mut self.fish[i]; if !still { f.x += f.v * dt; } if f.x > 1000.0 { f.x = -40.0; } if f.x < -40.0 { f.x = 1000.0; }
            let frame = (t * sprites::BIGFISH.fps + f.p) as i32 % sprites::BIGFISH.frames as i32; let (x0, y0, flip) = (f.x.round() as i32 - fw / 2, (f.y + (t * 1.1 + f.p).sin() * 8.0).round() as i32 - fh / 2, f.v < 0.0);
            for y in 0..fh { for x in 0..fw { let sx = if flip { fw - 1 - x } else { x }; let i = ((y * self.fishes.w as i32 + frame * fw + sx) * 4) as usize; let d = &self.fishes.data; if d[i + 3] > 127 { let c = Colour { b: d[i] as f32 / 255.0, g: d[i + 1] as f32 / 255.0, r: d[i + 2] as f32 / 255.0, a: 1.0 }; self.dot(x0 + x, y0 + y, c, 1.0); } } }
        }
        if n > 0.05 { for i in 0..26 { let p = i as f32 * 2.1; let (x, y) = ((48 + i * 146 % 864) as f32, (LINE + 36 + i * 74 % 168) as f32); let (x, y, a) = ((x + (t * 0.4 + p).sin() * 10.0).round() as i32, (y + (t * 0.3 + p).cos() * 8.0).round() as i32, n * clamp01((t * 0.9 + p).sin() * 1.2)); for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { self.dot(x + dx, y + dy, MINT, a); } } }
        if !still && self.rnd() < dt * 1.6 { let (x, p, s) = (120.0 + self.rnd() * 720.0, self.rnd() * 6.0, if self.rnd() < 0.3 { 4 } else { 2 }); self.bub.push(Bubble { x, y: (H - 40) as f32, p, s }); }
        for b in &mut self.bub { b.y -= (26 + b.s * 5) as f32 * dt; } self.bub.retain(|b| b.y > (LINE + 8) as f32);
        for i in 0..self.bub.len() { let b = &self.bub[i]; let (x, y, s) = ((b.x + (t * 2.0 + b.p).sin() * 4.0).round() as i32, b.y.round() as i32, b.s); for a in 0..s { for c in 0..s { self.dot(x + a, y + c, FOG, 0.6); } } }
    }
    /// Draws rows from `top` down, `size` units for two pixels (the size of one of Pebble's). Returns where the water surface is.
    pub fn draw(&self, p: &mut Painter, x: f32, y: f32, w: f32, h: f32, size: f32, top: f32) -> f32 {
        let k = key("scene"); let Some(pic) = p.pic(k, || Some(self.out.clone())) else { return y }; p.replace(&pic, &self.out);
        let size = p.crisp(size / 2.0); let top = top * 2.0; let sw = w / size; p.image(&pic, (((W as f32 - sw) / 2.0).round(), top, sw, h / size), (x, y, w, h), (size * p.scale).fract() < 0.02); y + (LINE as f32 - top) * size
    }
}
