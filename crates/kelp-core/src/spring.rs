//! One spring solver for the whole app. The four names and numbers match design.md and design/prototype/springs.js.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feel { pub k: f32, pub z: f32 }
/// Opening: bobs up and over a little, like something buoyant.
pub const SURFACE: Feel = Feel { k: 380.0, z: 0.72 };
/// Closing: quick, no bounce.
pub const SETTLE: Feel = Feel { k: 520.0, z: 1.0 };
/// Presses, drops, small reactions.
pub const NUDGE: Feel = Feel { k: 900.0, z: 0.6 };
/// Slow things: water level, record speed, nightfall.
pub const DRIFT: Feel = Feel { k: 60.0, z: 0.9 };

#[derive(Clone, Copy, Debug)]
pub struct Spring { pub x: f32, pub to: f32, pub v: f32, pub feel: Feel }

impl Spring {
    pub const fn new(x: f32, feel: Feel) -> Self { Spring { x, to: x, v: 0.0, feel } }
    pub fn aim(&mut self, to: f32) -> &mut Self { self.to = to; self }
    pub fn aim_with(&mut self, to: f32, feel: Feel) -> &mut Self { self.feel = feel; self.to = to; self }
    pub fn jump(&mut self, x: f32) -> &mut Self { self.x = x; self.to = x; self.v = 0.0; self }
    /// Small fixed steps keep the result the same at 60, 120 and 144 Hz.
    pub fn step(&mut self, dt: f32) -> f32 {
        if self.still() { return self.x; }
        let c = 2.0 * self.feel.z * self.feel.k.sqrt();
        let mut left = dt.min(0.05);
        while left > 0.0 {
            let h = left.min(1.0 / 480.0);
            self.v += (-self.feel.k * (self.x - self.to) - c * self.v) * h;
            self.x += self.v * h;
            left -= 1.0 / 480.0;
        }
        if (self.x - self.to).abs() < 0.002 && self.v.abs() < 0.02 { let to = self.to; self.jump(to); }
        self.x
    }
    pub fn still(&self) -> bool { self.x == self.to && self.v == 0.0 }
}

pub fn clamp01(x: f32) -> f32 { x.clamp(0.0, 1.0) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

#[cfg(test)]
mod tests {
    use super::*;
    fn run(hz: f32, secs: f32) -> f32 { let mut s = Spring::new(0.0, SURFACE); s.aim(100.0); for _ in 0..(hz * secs) as i32 { s.step(1.0 / hz); } s.x }
    #[test]
    fn same_at_any_refresh_rate() { for t in [0.1, 0.2, 0.4] { assert!((run(60.0, t) - run(240.0, t)).abs() < 3.5, "{t}"); } }
    #[test]
    fn surface_overshoots_and_settle_does_not() {
        for (feel, over) in [(SURFACE, true), (SETTLE, false)] {
            let mut s = Spring::new(0.0, feel); s.aim(1.0); let mut top: f32 = 0.0;
            for _ in 0..400 { top = top.max(s.step(1.0 / 144.0)); }
            assert_eq!(top > 1.005, over); assert!(s.still());
        }
    }
    #[test]
    fn reversing_keeps_speed() { let mut s = Spring::new(0.0, SURFACE); s.aim(100.0); for _ in 0..10 { s.step(0.007); } let v = s.v; s.aim(0.0); assert_eq!(s.v, v); s.step(0.002); assert!(s.v > 0.0); }
}
