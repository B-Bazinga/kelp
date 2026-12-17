//! Colours from docs/DESIGN.md. Nothing else in the code names a hex value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colour { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }
impl Colour {
    pub const fn hex(h: u32) -> Colour { Colour { r: ((h >> 16) & 255) as f32 / 255.0, g: ((h >> 8) & 255) as f32 / 255.0, b: (h & 255) as f32 / 255.0, a: 1.0 } }
    pub const fn a(self, a: f32) -> Colour { Colour { a, ..self } }
    pub fn mix(self, o: Colour, t: f32) -> Colour { let m = |a: f32, b: f32| a + (b - a) * t; Colour { r: m(self.r, o.r), g: m(self.g, o.g), b: m(self.b, o.b), a: m(self.a, o.a) } }
    fn lin(c: f32) -> f32 { if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }
    pub fn luma(self) -> f32 { 0.2126 * Self::lin(self.r) + 0.7152 * Self::lin(self.g) + 0.0722 * Self::lin(self.b) }
    pub fn contrast(self, o: Colour) -> f32 { let (a, b) = (self.luma(), o.luma()); (a.max(b) + 0.05) / (a.min(b) + 0.05) }
}
pub const FOG: Colour = Colour::hex(0xDCE8DF);
pub const FOAM: Colour = Colour::hex(0xF4F8F1);
pub const INK: Colour = Colour::hex(0x0C1F1A);
pub const MOSS: Colour = Colour::hex(0x3F5A50);
pub const FOREST: Colour = Colour::hex(0x0E4A3B);
pub const FOREST_2: Colour = Colour::hex(0x155B49);
pub const ABYSS: Colour = Colour::hex(0x062A23);
pub const GOLD: Colour = Colour::hex(0xE2AE2E);
/// One per view, as a fill, with ink text on it.
pub const GARIBALDI: Colour = Colour::hex(0xFF5A1F);
pub const SLATE: Colour = Colour::hex(0x070B0A);
pub const SLATE_2: Colour = Colour::hex(0x141C1A);
pub const SLATE_3: Colour = Colour::hex(0x202B28);
pub const MIST: Colour = Colour::hex(0x9DB3A9);
pub const MINT: Colour = Colour::hex(0x7FD6A8);
pub const CORAL: Colour = Colour::hex(0xFF8C66);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_is_readable() {
        for (t, on) in [(FOAM, SLATE), (MIST, SLATE), (MIST, SLATE_3), (INK, FOAM), (MOSS, FOAM), (MOSS, FOG), (INK, GOLD), (INK, GARIBALDI), (FOAM, FOREST_2), (MINT, SLATE_2), (CORAL, SLATE), (GOLD, SLATE_2)] { assert!(t.contrast(on) >= 4.5, "{t:?} on {on:?}: {}", t.contrast(on)); }
    }
}
