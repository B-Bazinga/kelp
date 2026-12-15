//! Draws a sample of everything into a PNG: cargo run -p kelp-ui --example sheet -- out.png 1.5
use kelp_ui::{gfx::*, host::{self, App, Name}, icons, record::*, scene::Scene, sprites, theme::*, ui::*};
struct Demo { r: Record, f: Forest, s: Scene, on: bool, text: String }
impl App for Demo {
    fn any(&mut self) -> &mut dyn std::any::Any { self }
    fn frame(&mut self, _: Name, ui: &mut Ui) -> (f32, f32, f32, f32) {
        let b: Vec<f32> = (0..32).map(|i| (0.4 + 0.4 * (i as f32 * 0.7).sin()).max(0.0)).collect();
        self.r.arm.aim(0.4); self.r.step(ui.dt, true); self.s.step(ui.dt, false);
        let surf = self.s.draw(ui.p, 0.0, 0.0, 720.0, 232.0, 1.5, 40.0); ui.p.pebble(&sprites::FLOAT, 340.0, surf + 60.0, 2.0, ui.t);
        if let Some(g) = ui.p.island(360.0, 132.0, 30.0, 15.0) { ui.p.fill(&g, SLATE); } ui.p.pebble(&sprites::SLEEP, 330.0, 29.0, 1.0, ui.t); ui.p.text(412.0, 15.0, "9:41", Style::new(Font::Time, 11.0).right(), FOAM);
        for k in 0..3 {
            let x = 12.0 + k as f32 * 236.0; ui.p.save(); ui.p.clip_round(x, 244.0, 224.0, 200.0, 14.0); ui.p.rect(x, 244.0, 224.0, 200.0, SLATE); ui.p.translate(x, 244.0);
            match k { 0 => ring(ui.p, 112.0, 100.0, 68.0, &b, GOLD, 1.0), 1 => tide(ui.p, 224.0, 200.0, &b, ui.t, GOLD, 1.0), _ => self.f.draw(ui.p, 224.0, 200.0, &b[..16], ui.t, ui.dt, GOLD, (112.0, 10.0), 1.0) }
            let c = ui.p.pic(key("c"), || decode(include_bytes!("../../../assets/scenes/cover_low_tide.png"), 300)); self.r.draw(ui.p, c.as_ref(), 112.0, 100.0, 136.0, 1.0, 0.5); ui.p.restore();
        }
        ui.p.text(20.0, 480.0, "Hello, I’m Pebble", Style::new(Font::Sign, 34.0), INK); ui.p.text(20.0, 520.0, "Keep Pebble around", Style::new(Font::Bold, 15.5), INK); ui.p.text(20.0, 541.0, "An otter who shows what Kelp is doing. 日本語 🎵", Style::new(Font::Text, 14.0), MOSS);
        if ui.toggle(1, "Pebble", 300.0, 508.0, self.on) { self.on = !self.on; } ui.button(2, "Start Kelp", 380.0, 500.0, 138.0, 54.0, INK, FOAM, Style::new(Font::Bold, 16.0)); ui.segment(3, "Motion", &["Full", "Light", "Still"], 715.0, 505.0, 1);
        ui.field(4, "Find", &mut self.text, "Search", 540.0, 462.0, 170.0, 34.0, BODY, false); ui.p.rect(0.0, 570.0, 720.0, 60.0, SLATE);
        for (i, ic) in [&icons::MUSIC_NOTES, &icons::TOTE, &icons::TIMER, &icons::ROBOT, &icons::SQUARES_FOUR, &icons::GEAR_SIX, &icons::PLAY, &icons::WAVES, &icons::CLAUDE, &icons::OPENAI, &icons::GOOGLEGEMINI, &icons::CODE, &icons::LINK].into_iter().enumerate() { ui.p.icon(ic, 30.0 + i as f32 * 34.0, 600.0, 20.0, MIST); }
        ui.p.text(700.0, 600.0, "18:24", Style::new(Font::Time, 40.0).track(-0.06).right(), FOAM); ui.p.text(480.0, 600.0, "A long name that ends early", STRONG.max(90.0), FOAM); (0.0, 0.0, 720.0, 640.0)
    }
}
fn main() {
    host::init(); let a: Vec<String> = std::env::args().collect(); let k: f32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1.0); let out = a[1].clone(); let t = std::time::Instant::now();
    let mut d = Demo { r: Record::default(), f: Forest::default(), s: Scene::new(false).unwrap(), on: false, text: String::new() };
    host::rehearse(&mut d, "demo", 720.0, 640.0, k, Some(FOAM), &mut |n, i, _, _| { if n == 20 { i.mouse = Some((320.0, 520.0)); i.pressed = true; i.down = true; } if n == 22 { i.released = true; i.down = false; } if n > 120 { None } else { Some((n == 120).then(|| out.clone())) } });
    println!("{:.2} ms a frame", t.elapsed().as_secs_f32() * 1000.0 / 121.0);
}
