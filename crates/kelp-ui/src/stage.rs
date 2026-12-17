//! The scenes behind the music: a painted cove at dusk, a lake under northern lights, a reef and a harbour in the rain.
//! They are drawn on Pebble's own pixel grid, and the sound moves them: the sun's path on the water, the height of the lights,
//! the bubbles. The paintings come from tooling/stage_art.py. Their alpha says what may move: 254 is sky, 253 is water.
use crate::{gfx::{decode, key, Painter, Pixels}, sprites::{self, Sheet}};
use kelp_core::{settings::{Drift, OwnScene, Part, Theme}, spring::clamp01};
const W: usize = 850;
const H: usize = 295;
/// How far Pebble's feet are above the bottom of the panel, in art pixels.
pub const GROUND: f32 = 23.0;
const SKY: u8 = 254;
const SEA: u8 = 253;

pub fn art(t: Theme) -> Option<&'static [u8]> { match t { Theme::Cover | Theme::Own => None, Theme::Sunset => Some(include_bytes!("../../../assets/stage/sunset.png")), Theme::Aurora => Some(include_bytes!("../../../assets/stage/aurora.png")), Theme::Reef => Some(include_bytes!("../../../assets/stage/reef.png")), Theme::Rain => Some(include_bytes!("../../../assets/stage/rain.png")) } }

struct Drop { x: f32, y: f32, v: f32, s: usize }
pub struct Stage { /** Which scene this is. */ pub tag: u64, pub theme: Theme, drift: Drift, shade: [f32; 3], /** The scene before, while it fades. */ was: Option<(Vec<u8>, f32)>, base: Pixels, kind: Vec<u8>, out: Pixels, line: usize, ground: Vec<usize>, b: [f32; 32], drawn: f64, drops: Vec<Drop>, rings: Vec<(f32, f32, f32)>, seed: u32, beat: f32, fish: Option<Pixels>, jelly: Option<Pixels> }

fn fast(x: f32) -> f32 { let x = (x * 0.159_154_94).rem_euclid(1.0); let y = if x < 0.5 { 16.0 * x * (0.5 - x) } else { -16.0 * (x - 0.5) * (1.0 - x) }; 0.225 * (y * y.abs() - y) + y }
const BAYER: [f32; 16] = [0.03, 0.53, 0.16, 0.66, 0.78, 0.28, 0.91, 0.41, 0.22, 0.72, 0.09, 0.59, 0.97, 0.47, 0.84, 0.34];

impl Stage {
    pub fn new(theme: Theme) -> Option<Stage> {
        let mut base = decode(art(theme)?, 4096)?; if base.w as usize != W || base.h as usize != H { return None; }
        let kind: Vec<u8> = base.data.chunks_exact(4).map(|p| p[3]).collect(); for p in base.data.chunks_exact_mut(4) { p[3] = 255; }
        let line = kind.iter().position(|k| *k == SEA).map_or(H, |i| i / W); let ground = (0..W).map(|x| (0..H).rev().find(|y| kind[y * W + x] != 255).map_or(H, |y| y + 1)).collect(); let reef = theme == Theme::Reef;
        Some(Stage { tag: key(theme as u8), drift: Drift::Nothing, shade: [0.0; 3], was: None, theme, out: base.clone(), base, kind, line, ground, b: [0.0; 32], drawn: -9.0, drops: vec![], rings: vec![], seed: 11, beat: 0.0, fish: if reef { decode(sprites::FISH.png, 4096) } else { None }, jelly: if reef { decode(sprites::JELLY.png, 4096) } else { None } })
    }
    pub fn tag(s: &OwnScene) -> u64 { key((&s.file, s.drift as u8, s.part as u8, s.photo)) }
    /// Any picture, of any shape. It is cut to the panel, darkened until words can be read on it, and turned into pixels unless it should stay a photo.
    pub fn own(px: &Pixels, s: &OwnScene) -> Option<Stage> {
        let (w, h) = (px.w as f32, px.h as f32); if w < 8.0 || h < 8.0 { return None; } let grain = if s.photo { 1 } else { 2 }; let (gw, gh) = (W / grain, H.div_ceil(grain)); let k = (w / W as f32).min(h / H as f32); let (cw, ch) = (W as f32 * k, H as f32 * k); let (x0, y0) = ((w - cw) / 2.0, (h - ch) * match s.part { Part::Top => 0.0, Part::Middle => 0.5, Part::Bottom => 1.0 }); let step = k * grain as f32;
        // Every small square is the middle colour of what it covers.
        let mut a = vec![[0f32; 3]; gw * gh]; for y in 0..gh { for x in 0..gw { let (l, t) = (x0 + x as f32 * step, y0 + y as f32 * step); let (x1, x2) = (l.max(0.0) as u32, ((l + step).ceil().max(l + 1.0) as u32).min(px.w)); let (y1, y2) = (t.max(0.0) as u32, ((t + step).ceil().max(t + 1.0) as u32).min(px.h)); let (mut c, mut n) = ([0f32; 3], 0.0f32); let jump = (((x2.saturating_sub(x1)) / 6).max(1)) as usize; for yy in (y1.min(px.h - 1)..y2).step_by(jump) { for xx in (x1.min(px.w - 1)..x2).step_by(jump) { let i = ((yy * px.w + xx) * 4) as usize; for q in 0..3 { c[q] += px.data[i + q] as f32; } n += 1.0; } } a[y * gw + x] = c.map(|v| v / n.max(1.0)); } }
        let light = |c: &[f32; 3]| 0.11 * c[0] + 0.59 * c[1] + 0.30 * c[2]; let (mut sum, mut n) = (0.0, 0.0); for y in 0..gh { for x in gw / 3..gw { sum += light(&a[y * gw + x]); n += 1.0; } } let dim = (74.0 / (sum / n as f32).max(1.0)).min(1.0);
        // The strongest colour in it is the light that answers to the music.
        let mut best = (0.0, [150.0, 210.0, 120.0]); for c in &a { let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2])); if (hi - lo) * hi > best.0 { best = ((hi - lo) * hi, c.map(|v| v / hi.max(1.0) * 235.0)); } }
        let mut base = Pixels::new(W as u32, H as u32); for y in 0..H { for x in 0..W { let (gx, gy) = ((x / grain).min(gw - 1), (y / grain).min(gh - 1)); let c = a[gy * gw + gx]; let i = (y * W + x) * 4; let low = dim + (1.0 - dim) * 0.35 * (1.0 - x as f32 / (W as f32 * 0.4)).max(0.0); for q in 0..3 { let v = c[q] * low; base.data[i + q] = if s.photo { v } else { let v = v / 255.0 * 20.0; (v.floor() + (v.fract() > BAYER[(gy & 3) * 4 + (gx & 3)]) as u8 as f32) / 20.0 * 255.0 }.clamp(0.0, 255.0) as u8; } base.data[i + 3] = 255; } }
        Some(Stage { tag: Stage::tag(s), theme: Theme::Own, drift: s.drift, shade: best.1, was: None, out: base.clone(), base, kind: vec![SKY; W * H], line: H, ground: vec![H; W], b: [0.0; 32], drawn: -9.0, drops: vec![], rings: vec![], seed: 11, beat: 0.0, fish: None, jelly: None })
    }
    /// Starts from the picture of another scene and fades over.
    pub fn after(mut self, old: &Stage) -> Stage { self.was = Some((old.out.data.clone(), 0.0)); self }
    fn rnd(&mut self) -> f32 { self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345); ((self.seed >> 8) & 0xFFFF) as f32 / 65_536.0 }
    /// Adds light to a pixel that may move. `only` says which kind.
    fn glow(&mut self, x: i32, y: i32, c: [f32; 3], a: f32, only: u8) { if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 { return; } let i = y as usize * W + x as usize; if self.kind[i] != only { return; } for k in 0..3 { let o = &mut self.out.data[i * 4 + k]; *o = (*o as f32 + (c[k] - *o as f32) * a) as u8; } }
    fn paint(&mut self, s: &Sheet, strip: &Pixels, frame: u32, x: i32, y: i32, flip: bool, a: f32) { for sy in 0..s.h as i32 { for sx in 0..s.w as i32 { let fx = if flip { s.w as i32 - 1 - sx } else { sx }; let j = ((sy as u32 * strip.w + frame * s.w + fx as u32) * 4) as usize; if strip.data[j + 3] > 127 { let c = [strip.data[j] as f32, strip.data[j + 1] as f32, strip.data[j + 2] as f32]; self.glow(x + sx, y + sy, c, a, SKY); } } } }

    /// Moves everything on to time `t`. `b` is the sound, 32 bands from low to high. Returns whether the picture changed.
    fn step(&mut self, b: &[f32], t: f64, still: bool) -> bool {
        // Pixel art has its own pace. Twenty four pictures a second is plenty.
        if t >= self.drawn && t - self.drawn < 0.04 { return false; } let dt = (t - self.drawn).clamp(0.0, 0.1) as f32; self.drawn = t; let t = if still { 3.0 } else { (t % 10_000.0) as f32 };
        for (s, v) in self.b.iter_mut().zip(b) { let v = if still { 0.0 } else { *v }; *s += (v - *s) * if v > *s { 0.65 } else { 0.22 }; } let low = (self.b[0] + self.b[1] + self.b[2] + self.b[3]) / 4.0; let hit = low > self.beat + 0.12; self.beat += (low - self.beat) * 0.2;
        self.out.data.copy_from_slice(&self.base.data);
        // Water: rows slide sideways by whole pixels, more towards the viewer.
        for y in self.line + 1..H { let d = (y - self.line) as f32 / (H - self.line) as f32; let s = (fast(t * (0.9 + d * 0.5) + y as f32 * 0.62) * (1.0 + d * 3.2)).round() as i32; if s == 0 { continue; } let row = y * W; for x in 0..W { if self.kind[row + x] != SEA { continue; } let from = (x as i32 - s).clamp(0, W as i32 - 1) as usize; if self.kind[row + from] != SEA { continue; } let (a, z) = ((row + x) * 4, (row + from) * 4); for k in 0..3 { self.out.data[a + k] = self.base.data[z + k]; } } }
        match self.theme { Theme::Sunset => self.sunset(t), Theme::Aurora => self.aurora(t), Theme::Reef => self.reef(t, dt, hit, still), Theme::Rain => self.rain(dt, still), Theme::Own => self.drift(t, dt, still), Theme::Cover => {} }
        if let Some((w, k)) = &mut self.was { *k += dt / 0.7; let a = (clamp01(*k) * 256.0) as u32; for (o, w) in self.out.data.iter_mut().zip(w.iter()) { *o = ((*o as u32 * a + *w as u32 * (256 - a)) >> 8) as u8; } if *k >= 1.0 || still { self.was = None; } } true
    }
    /// The light the sun lays on the water is the sound, low notes far out, high ones close by.
    fn sunset(&mut self, t: f32) {
        for y in self.line + 2..H { let n = y - self.line - 2; if n % 3 == 2 { continue; } let v = self.b[(n / 3 * 32 / 24).min(31)]; if v < 0.04 { continue; } let half = (8.0 + v * 78.0) as i32; let o = (fast(t * 1.6 + y as f32 * 0.9) * 4.0) as i32; let c = if v > 0.6 { [174.0, 233.0, 255.0] } else if v > 0.3 { [116.0, 199.0, 255.0] } else { [88.0, 146.0, 246.0] }; for x in -half..=half { let e = 1.0 - (x.abs() as f32 / half as f32); if e * 1.7 > BAYER[(y & 3) * 4 + (x & 3) as usize] { self.glow(684 + o + x, y as i32, c, 0.8, SEA); } } }
        for i in 0..3 { let i = i as f32; let x = (t * (9.0 + i * 1.5) + i * 34.0 + 120.0) % 1000.0 - 60.0; let y = 96.0 + i * 9.0 + fast(t * 0.7 + i) * 5.0; let up = fast(t * 5.0 + i * 2.0) > 0.0; for (dx, dy) in if up { [(-3, -2), (-2, -1), (-1, 0), (1, 0), (2, -1), (3, -2)] } else { [(-4, 0), (-3, 0), (-2, -1), (2, -1), (3, 0), (4, 0)] } { self.glow(x as i32 + dx, y as i32 + dy, [56.0, 26.0, 34.0], 1.0, SKY); } }
    }
    /// Curtains of light. Every column stands as tall as its part of the sound, and they all breathe slowly on their own.
    fn aurora(&mut self, t: f32) {
        const LOW: [f32; 3] = [156.0, 240.0, 96.0]; const MID: [f32; 3] = [196.0, 196.0, 60.0]; const TOP: [f32; 3] = [206.0, 92.0, 132.0];
        for x in 0..W { let u = x as f32; for layer in 0..2 { let l = layer as f32;
            let wave = fast(u * 0.011 + t * 0.16 + l * 2.1) * 20.0 + fast(u * 0.027 - t * 0.23 + l) * 9.0; let foot = 146.0 - l * 30.0 + wave; let i = (u / W as f32 * 22.0 + l * 4.0) % 31.0; let f = i.fract(); let v = self.b[i as usize] * (1.0 - f) + self.b[i as usize + 1] * f;
            let fold = 0.5 + 0.5 * fast(u * 0.09 + fast(u * 0.021 + t * 0.3) * 3.0 + t * 0.5); let soft = 0.5 + 0.5 * fast(u * 0.008 - t * 0.1 + l * 3.0); let tall = (30.0 + 34.0 * soft + v * 74.0) * (0.72 + 0.28 * fold); let strong = (0.16 + 0.16 * soft + 0.5 * v) * (0.45 + 0.55 * fold) * if layer == 0 { 1.0 } else { 0.7 };
            let (y0, y1) = ((foot - tall).max(2.0) as i32, foot as i32);
            for y in y0..y1 { let h = (foot - y as f32) / tall; let a = strong * (1.0 - h) * (1.0 - h * 0.4) * clamp01((foot - y as f32) / 7.0); let q = a * 7.0; let q = (q.floor() + (q.fract() > BAYER[(y as usize & 3) * 4 + (x & 3)]) as u8 as f32) / 7.0; if q <= 0.0 { continue; } let c = if h < 0.45 { let k = h / 0.45; [LOW[0] + (MID[0] - LOW[0]) * k, LOW[1] + (MID[1] - LOW[1]) * k, LOW[2] + (MID[2] - LOW[2]) * k] } else { let k = (h - 0.45) / 0.55; [MID[0] + (TOP[0] - MID[0]) * k, MID[1] + (TOP[1] - MID[1]) * k, MID[2] + (TOP[2] - MID[2]) * k] }; self.glow(x as i32, y, c, q, SKY); }
            // And once more, faintly, on the lake.
            if layer == 0 { let deep = (tall * 0.45) as i32; for k in 0..deep { let y = self.line as i32 + 3 + k; if (y + (t * 2.0) as i32) % 3 == 0 { continue; } let a = strong * 0.55 * (1.0 - k as f32 / deep as f32); if a * 2.0 > BAYER[(y as usize & 3) * 4 + (x & 3)] { self.glow(x as i32, y, LOW, 0.2 + a * 0.3, SEA); } } }
        } }
    }
    fn reef(&mut self, t: f32, dt: f32, hit: bool, still: bool) {
        for i in 0..5 { let i = i as f32; let a = 0.05 + 0.04 * fast(t * 0.5 + i * 1.9) + self.b[(i * 3.0) as usize] * 0.10; let x0 = 70.0 + i * 168.0 + fast(t * 0.12 + i) * 16.0; for y in 20..250 { let k = (y - 20) as f32; let (l, r) = (x0 + k * 0.42, x0 + 24.0 + k * 0.60); let a = a * clamp01(1.15 - k / 230.0) * clamp01(k / 40.0); for x in l as i32..r as i32 { let q = a * 24.0; if q.fract() > BAYER[(y as usize & 3) * 4 + (x as usize & 3)] || q >= 1.0 { self.glow(x, y, [196.0, 214.0, 168.0], (q.floor() + 1.0) / 24.0, SKY); } } } }
        if let Some(f) = self.fish.take() { let s = &sprites::FISH; for i in 0..6 { let q = i as f32; let v = (12.0 + (i * 5 % 9) as f32) * if i % 2 == 1 { -1.0 } else { 1.0 }; let x = (q * 151.0 + t * v).rem_euclid(W as f32 + 60.0) - 30.0; let y = 172.0 + (i * 47 % 74) as f32 + fast(t * 1.1 + q * 1.7) * 4.0; self.paint(s, &f, (t * s.fps + q) as u32 % s.frames, x as i32, y as i32, v < 0.0, 0.9); } self.fish = Some(f); }
        if let Some(f) = self.jelly.take() { let s = &sprites::JELLY; for (x, y, q) in [(318.0, 196.0, 0.0), (560.0, 150.0, 2.4)] { self.paint(s, &f, (t * s.fps + q) as u32 % s.frames, (x + fast(t * 0.2 + q) * 18.0) as i32, (y + fast(t * 0.45 + q) * 9.0 - self.beat * 10.0) as i32, false, 0.75); } self.jelly = Some(f); }
        if !still { let n = if hit { 4 } else { (self.rnd() < dt * 2.4) as usize }; for _ in 0..n { let at = [92.0, 150.0, 676.0, 806.0][(self.rnd() * 4.0) as usize & 3]; let d = Drop { x: at + self.rnd() * 22.0 - 11.0, y: 268.0, v: 24.0 + self.rnd() * 22.0, s: if self.rnd() < 0.35 { 3 } else { 2 } }; if self.drops.len() < 90 { self.drops.push(d); } } }
        for d in &mut self.drops { d.y -= d.v * dt; } self.drops.retain(|d| d.y > 40.0);
        for i in 0..self.drops.len() { let d = &self.drops[i]; let (x, y, s) = ((d.x + fast(t * 2.0 + d.v) * 2.0) as i32, d.y as i32, d.s as i32); for a in 0..s { for c in 0..s { self.glow(x + a, y + c, if a == 0 && c == 0 { [248.0, 255.0, 244.0] } else { [206.0, 220.0, 170.0] }, 0.75, SKY); } } }
    }
    /// In front of a picture of their own: light from below that stands as tall as the sound, and whatever they chose to drift by.
    fn drift(&mut self, t: f32, dt: f32, still: bool) {
        if self.drift == Drift::Nothing { return; } let c = self.shade;
        for x in 0..W { let u = x as f32 / W as f32 * 30.0; let i = u as usize; let f = u.fract(); let v = self.b[i] * (1.0 - f) + self.b[i + 1] * f; let tall = 10.0 + v * 92.0; for y in (H - tall as usize)..H { let h = (H - y) as f32 / tall; let q = (0.10 + 0.42 * v) * (1.0 - h) * 6.0; let q = (q.floor() + (q.fract() > BAYER[(y / 2 & 3) * 4 + (x / 2 & 3)]) as u8 as f32) / 6.0; if q > 0.0 { self.glow(x as i32, y as i32, c, q, SKY); } } }
        match self.drift {
            Drift::Rain => self.rain(dt, still),
            Drift::Snow => { while self.drops.len() < 130 { let d = Drop { x: self.rnd() * W as f32, y: self.rnd() * H as f32, v: 14.0 + self.rnd() * 26.0, s: if self.rnd() < 0.3 { 3 } else { 2 } }; self.drops.push(d); } for i in 0..self.drops.len() { if !still { let k = 1.0 + self.beat * 1.6; let d = &mut self.drops[i]; d.y += d.v * k * dt; if d.y > H as f32 { d.y = -4.0; } } let d = &self.drops[i]; let (x, y, s) = (((d.x + fast(t * 0.7 + d.v) * 9.0) / 2.0) as i32 * 2, (d.y / 2.0) as i32 * 2, d.s as i32); for a in 0..s { for b in 0..s { self.glow(x + a, y + b, [255.0, 252.0, 246.0], 0.35 + 0.02 * self.drops[i].v.min(30.0), SKY); } } } }
            _ => { while self.drops.len() < 34 { let d = Drop { x: self.rnd() * W as f32, y: self.rnd() * H as f32, v: 5.0 + self.rnd() * 13.0, s: 2 }; self.drops.push(d); } for i in 0..self.drops.len() { if !still { let d = &mut self.drops[i]; d.y -= d.v * (1.0 + self.beat * 3.0) * dt; if d.y < -6.0 { d.y = H as f32 + 4.0; } } let d = &self.drops[i]; let (x, y, v) = (((d.x + fast(t * 0.5 + d.v * 3.0) * 22.0) / 2.0) as i32 * 2, (d.y / 2.0) as i32 * 2, d.v); let a = clamp01(0.35 + 0.35 * fast(t * 1.3 + v * 5.0) + self.beat * 0.7); for (dx, dy, k) in [(0, 0, 1.0), (1, 0, 1.0), (0, 1, 1.0), (1, 1, 1.0), (-2, 0, 0.35), (-2, 1, 0.35), (3, 0, 0.35), (3, 1, 0.35), (0, -2, 0.35), (1, -2, 0.35), (0, 3, 0.35), (1, 3, 0.35)] { self.glow(x + dx, y + dy, [176.0, 244.0, 255.0], a * k, SKY); } } }
        }
    }
    fn rain(&mut self, dt: f32, still: bool) {
        let want = 150 + (self.beat * 170.0) as usize; while self.drops.len() < want { let d = Drop { x: self.rnd() * 900.0, y: self.rnd() * -280.0, v: 330.0 + self.rnd() * 190.0, s: 5 + (self.rnd() * 7.0) as usize }; self.drops.push(d); }
        for i in 0..self.drops.len() { if !still { self.drops[i].y += self.drops[i].v * dt; self.drops[i].x -= self.drops[i].v * dt * 0.14; } let (x, y, v, s) = { let d = &self.drops[i]; (d.x, d.y, d.v, d.s) }; let col = (x as i32).clamp(0, W as i32 - 1) as usize; let end = if v > 440.0 { self.ground[col].min(H) } else { (self.line + (i * 13) % 50).min(H) } as f32;
            if y > end.min(self.ground[col] as f32) { if self.rings.len() < 60 { let y = end.min(self.ground[col] as f32); self.rings.push((x, y, 0.0)); } if self.drops.len() > want { self.drops[i].y = 9e3; } else { self.drops[i].x = self.rnd() * 950.0; self.drops[i].y = -12.0 - self.rnd() * 50.0; } continue; }
            let a = if v > 440.0 { 0.42 } else { 0.22 }; for k in 0..s as i32 { let (px, py) = (x as i32 + k / 6, y as i32 - k); if py < 34 { continue; } let a = a * clamp01((py - 34) as f32 / 60.0); self.glow(px, py, [196.0, 178.0, 150.0], a, SKY); self.glow(px, py, [196.0, 178.0, 150.0], a, SEA); } }
        self.drops.retain(|d| d.y < 5e3); for r in &mut self.rings { r.2 += dt * 3.4; } self.rings.retain(|r| r.2 < 1.0);
        for i in 0..self.rings.len() { let (x, y, a) = self.rings[i]; let (x, y) = (x as i32, y as i32); let on = self.ground[x.clamp(0, W as i32 - 1) as usize] as i32 <= y; if self.theme == Theme::Own { continue; } if on { let h = (a * 5.0) as i32; for d in [-1, 1] { self.glow(x + d * (1 + h), y - 3 + (h - 2).abs(), [214.0, 200.0, 178.0], 0.7 * (1.0 - a), SKY); self.glow(x + d * (1 + h), y - 3 + (h - 2).abs(), [214.0, 200.0, 178.0], 0.7 * (1.0 - a), SEA); } } else { let w = 2 + (a * 6.0) as i32; for d in [-w, w, -w + 1, w - 1] { self.glow(x + d, y, [190.0, 170.0, 138.0], 0.5 * (1.0 - a), SEA); } } }
    }

    /// Draws the panel-sized picture with its bottom right corner at (w, h). Returns how big one art pixel is.
    pub fn draw(&mut self, p: &mut Painter, w: f32, h: f32, b: &[f32], t: f64, still: bool) -> f32 {
        let g = (1..6).map(|n| n as f32 / p.scale).find(|g| g * W as f32 >= w - 0.5 && g * H as f32 >= h - 0.5).unwrap_or(1.0); let k = key("stage"); let fresh = self.step(b, t, still);
        let Some(pic) = p.pic(k, || Some(self.out.clone())) else { return g }; if fresh { p.replace(&pic, &self.out); } let (sw, sh) = (w / g, h / g); p.image(&pic, (W as f32 - sw, H as f32 - sh, sw, sh), (0.0, 0.0, w, h), true); g
    }
}
