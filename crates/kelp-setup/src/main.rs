//! Kelp's installer and uninstaller, in one file with everything it installs.
//! `KelpSetup.exe [/silent] [/dir "folder"] [/desktop] [/nopath] [/nolaunch]`, or `/uninstall [/silent] [/purge]`.
#![windows_subsystem = "windows"]
mod pack;
mod work;

use kelp_core::spring::{Spring, SETTLE, SURFACE};
use kelp_ui::{host::{self, defer, App, Name, Spec}, icons, scene::Scene, sprites, theme::*, ui::{id, Role}, Font, Key, Style, Ui};
use std::{path::PathBuf, sync::{mpsc::{channel, Receiver}, Arc}};
use windows::Win32::{Foundation::{HWND, LPARAM, WPARAM}, System::Com::*, UI::Shell::*};
use work::{Plan, Told};

const WIN: Name = "setup";
const HEAD: Style = Style::new(Font::Bold, 15.5);
const NOTE: Style = Style::new(Font::Text, 14.0);
const SMALL: Style = Style::new(Font::Bold, 15.0);
const BIG: Style = Style::new(Font::Bold, 16.5);
#[derive(PartialEq)]
enum Step { Ask, Busy, Done, Failed(String) }
enum News { At(f32), End(Told) }
struct Setup { plan: Plan, off: bool, files: Arc<Vec<(String, Vec<u8>)>>, me: Arc<Vec<u8>>, had: Option<String>, step: Step, rx: Option<Receiver<News>>, bar: Spring, began: f64, real: f32, scene: Option<Scene>, up: Spring }

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let has = |n: &str| a.iter().any(|x| x.eq_ignore_ascii_case(n)); let after = |n: &str| a.iter().position(|x| x.eq_ignore_ascii_case(n)).and_then(|i| a.get(i + 1));
    if has("/pack") { if a.len() < 2 || pack::pack(&a[1], &a[2..]).is_err() { std::process::exit(1); } return; }
    host::init(); let off = has("/uninstall"); let exe = std::env::current_exe().unwrap_or_default(); let all = std::fs::read(&exe).unwrap_or_default(); let (me, files) = pack::split(&all); let found = work::found(); let here = exe.parent().map(PathBuf::from).unwrap_or_default();
    let dir = after("/dir").map(PathBuf::from).unwrap_or_else(|| if off { here } else { found.as_ref().map(|f| f.0.clone()).unwrap_or_else(work::usual) });
    let plan = Plan { dir, desktop: has("/desktop"), path: !has("/nopath"), purge: has("/purge") }; let (me, files) = (Arc::new(me.to_vec()), Arc::new(files.unwrap_or_default()));
    if has("/silent") {
        let r = if off { work::uninstall(&plan, &|_| ()) } else { work::install(&plan, &files, &me, &|_| ()) };
        match r { Ok(()) => if off { work::vanish(&plan.dir); } else if !has("/nolaunch") { work::launch(&plan.dir); }, Err(e) => { eprintln!("{e}"); std::process::exit(1) } } return;
    }
    let s = Setup { plan, off, files, me, had: found.map(|f| f.1).filter(|_| !off), step: Step::Ask, rx: None, bar: Spring::new(0.0, SETTLE), began: 0.0, real: 0.0, scene: Scene::new(false), up: Spring::new(1.0, SURFACE) };
    if let Some(d) = after("/shots") { return shots(s, d); }
    host::run(Box::new(s), || host::open(WIN, Spec { title: "Kelp Setup", w: 720.0, h: 560.0, layered: false, origin: (0, 0), scale: 1.0, caption: 232.0, cover: false }, true)); host::end()
}
fn with(f: impl FnOnce(&mut Setup)) { host::with_app(|a| if let Some(s) = a.any().downcast_mut::<Setup>() { f(s) }); host::wake(WIN); }
/// Always ends in a folder of Kelp's own.
fn pick() -> Option<PathBuf> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?; d.SetOptions(d.GetOptions().ok()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?; d.Show(host::hwnd(WIN)).ok()?;
        let p = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?; let s = p.to_string().ok(); CoTaskMemFree(Some(p.0 as _)); let p = PathBuf::from(s?); Some(if p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("Kelp")) { p } else { p.join("Kelp") })
    }
}
fn row(ui: &mut Ui, y: f32, title: &str, note: &str, line: bool) { if line { ui.p.rect(34.0, y, 652.0, 1.0, INK.a(0.1)); } ui.p.text(34.0, y + 27.0, title, HEAD, INK); ui.p.text(34.0, y + 49.0, note, NOTE.max(570.0), MOSS); }

impl Setup {
    fn go(&mut self, t: f64) {
        let (tx, rx) = channel(); let (p, f, me, off) = (self.plan.clone(), self.files.clone(), self.me.clone(), self.off); self.rx = Some(rx); self.step = Step::Busy; self.began = t; self.real = 0.0; self.bar.jump(0.0);
        std::thread::spawn(move || { unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let say = |v| { let _ = tx.send(News::At(v)); }; let r = if off { work::uninstall(&p, &say) } else { work::install(&p, &f, &me, &say) }; let _ = tx.send(News::End(r)); });
    }
    fn news(&mut self, ui: &Ui) {
        if let Some(rx) = &self.rx { let mut end = None; while let Ok(n) = rx.try_recv() { match n { News::At(v) => self.real = v, News::End(r) => end = Some(r) } } match end { Some(Err(e)) => { self.step = Step::Failed(e); self.rx = None; return; } Some(Ok(())) => { self.real = 1.0; self.rx = None; } None => {} } }
        // Copying takes a blink. The swim lasts long enough to be seen.
        self.bar.aim(if ui.still { self.real } else { self.real.min(((ui.t - self.began) / 1.5) as f32) }); if self.rx.is_none() && self.bar.x > 0.985 { self.step = Step::Done; }
    }
    fn end(&self) { if self.step == Step::Busy { return; } if self.off && self.step == Step::Done { work::vanish(&self.plan.dir); } host::quit(); }
    fn cove(&mut self, ui: &mut Ui, gone: bool) {
        let t = if ui.still { 0.0 } else { ui.t }; let Some(c) = &mut self.scene else { return }; c.night.aim(gone as u8 as f32); c.step(ui.dt, ui.still); let sea = c.draw(ui.p, 0.0, 0.0, 720.0, 232.0, 1.5, 40.0); let bob = (t * 1.6).sin() as f32 * 3.0;
        let (s, x, y) = if self.step == Step::Busy { (&sprites::SWIM, -60.0 + 840.0 * self.bar.x, sea + bob) } else { (&sprites::FLOAT, 353.0, sea + bob) };
        if self.up.x > 0.01 { ui.p.save(); ui.p.clip(0.0, 0.0, 720.0, 232.0); let k = ui.p.crisp(1.4); ui.p.pebble(s, x, y + 10.0 * k + (1.0 - self.up.x) * 170.0, k, t); ui.p.restore(); } if !ui.still { ui.later(1.0 / 60.0); }
        if !gone { if let Some(g) = ui.p.island(360.0, 140.0, 30.0, 15.0, 0.0) { ui.p.fill(&g, SLATE); let k = ui.p.crisp(0.8); ui.p.pebble(sprites::SLEEP.little(), 324.0, 25.0, k, t); ui.p.text(418.0, 15.0, "Kelp", Style::new(Font::Bold, 13.0).right(), FOAM); } }
    }
    fn ask(&mut self, ui: &mut Ui) {
        if self.off {
            row(ui, 318.0, "Keep my settings and Pouch", "They stay on this PC in case you come back.", false); if ui.toggle(id("keep"), "Keep my settings and Pouch", 628.0, 339.0, !self.plan.purge) { self.plan.purge ^= true; }
            row(ui, 390.0, "Agents go back to normal", "Kelp takes its own lines out of their settings and leaves the rest.", true);
            if ui.button(id("no"), "Cancel", 412.0, 478.0, 110.0, 56.0, FOG, INK, SMALL) { self.end(); } if ui.button(id("go"), "Remove Kelp", 532.0, 478.0, 154.0, 56.0, INK, FOAM, BIG) { self.go(ui.t); } return;
        }
        row(ui, 318.0, "Put a shortcut on the desktop", "Kelp is always in the Start menu.", false); if ui.toggle(id("desk"), "Put a shortcut on the desktop", 628.0, 339.0, self.plan.desktop) { self.plan.desktop ^= true; }
        row(ui, 390.0, "Use kelp in a terminal", "Adds the kelp command to your PATH, for things like kelp timer 25m tea.", true); if ui.toggle(id("path"), "Use kelp in a terminal", 628.0, 411.0, self.plan.path) { self.plan.path ^= true; }
        let size = (self.files.iter().map(|f| f.1.len()).sum::<usize>() + self.me.len()) as f32 / 1_048_576.0; ui.p.text(34.0, 496.0, &format!("{size:.1} MB, for your account only. No administrator needed."), NOTE, MOSS);
        let d = self.plan.dir.display().to_string(); let d = std::env::var("USERPROFILE").ok().and_then(|h| d.strip_prefix(&h).map(|r| format!("~{r}"))).unwrap_or(d); let w = ui.p.text(34.0, 519.0, &d, NOTE.max(380.0), INK);
        if self.had.is_none() { let x = 44.0 + w; let h = ui.hit(id("dir"), Role::Button, "Change the folder", x - 6.0, 505.0, 66.0, 28.0); ui.p.text(x, 519.0, "Change", Style::new(Font::Bold, 14.0), if h.hover { INK } else { FOREST_2 }); ui.outline(h, x - 6.0, 505.0, 66.0, 28.0, 8.0); if h.click { defer(|| if let Some(p) = pick() { with(|s| s.plan.dir = p); }); } }
        if ui.button(id("go"), if self.had.is_some() { "Update" } else { "Install" }, 562.0, 478.0, 124.0, 56.0, INK, FOAM, BIG) { self.go(ui.t); }
    }
}
impl App for Setup {
    fn any(&mut self) -> &mut dyn std::any::Any { self }
    fn message(&mut self, _: Name, _: HWND, _: u32, _: WPARAM, _: LPARAM) -> Option<isize> { None }
    fn closed(&mut self, _: Name) { self.end(); }
    fn frame(&mut self, _: Name, ui: &mut Ui) -> (f32, f32, f32, f32) {
        if self.step == Step::Busy { self.news(ui); ui.animate(); } let gone = self.off && self.step == Step::Done; self.up.aim(!gone as u8 as f32); for s in [&mut self.up, &mut self.bar] { if ui.still { let to = s.to; s.jump(to); } else { s.step(ui.dt); } } self.cove(ui, gone);
        if self.step != Step::Busy && (ui.icon_button(id("close"), &icons::X, "Close", 697.0, 19.0, 12.0, 30.0, if gone { FOAM } else { INK }, false) || ui.i.key(Key::Escape)) { self.end(); }
        let title = match (&self.step, self.off) { (Step::Failed(_), _) => "That did not work", (Step::Ask, true) => "Remove Kelp?", (Step::Busy, true) => "Packing up", (Step::Done, true) => "Kelp is gone", (Step::Ask, _) if self.had.is_some() => "Update Kelp", (Step::Ask, _) => "Install Kelp", (Step::Busy, _) => "Swimming over", (Step::Done, _) => "Kelp is ready" };
        ui.p.text(34.0, 276.0, title, Style::new(Font::Sign, 36.0), INK); let para = |ui: &mut Ui, s: &str, c| { ui.p.block(34.0, 312.0, s, NOTE.wrap(640.0, 6, 21.0), c); };
        match &self.step {
            Step::Ask => self.ask(ui),
            Step::Busy => { let f = self.bar.x.clamp(0.0, 1.0); ui.p.round(34.0, 330.0, 652.0, 12.0, 6.0, FOG); ui.p.round(34.0, 330.0, (652.0 * f).max(12.0), 12.0, 6.0, GOLD); ui.p.text(34.0, 368.0, if self.off { "Closing Kelp and tidying up." } else { "Closing Kelp if it is open, then copying the files." }, NOTE, MOSS); }
            Step::Done if self.off => { para(ui, if self.plan.purge { "Your settings and Pouch are gone too. Thank you for trying it." } else { "Your settings and Pouch are still here if you come back. Thank you for trying it." }, MOSS); if ui.button(id("bye"), "Close", 576.0, 478.0, 110.0, 56.0, INK, FOAM, BIG) { self.end(); } }
            Step::Done => { para(ui, "It hangs at the top of your screen. Click it, or press Alt+Shift+K, and it opens. To remove it later, use Installed apps in Windows settings.", MOSS); if ui.button(id("open"), "Open Kelp", 544.0, 478.0, 142.0, 56.0, INK, FOAM, BIG) { work::launch(&self.plan.dir); self.end(); } }
            Step::Failed(e) => { let e = e.clone(); para(ui, &e, INK); if ui.button(id("again"), "Try again", 552.0, 478.0, 134.0, 56.0, INK, FOAM, BIG) { self.step = Step::Ask; } }
        }
        (0.0, 0.0, 0.0, 0.0)
    }
}
/// Pictures of every screen, for checking the design.
fn shots(mut s: Setup, dir: &str) {
    let _ = std::fs::create_dir_all(dir); let go = |s: &mut Setup, n: &str| { let f = format!("{dir}/{n}.png"); let mut k = 0; host::rehearse(s, WIN, 720.0, 560.0, 1.5, Some(FOAM), &mut |_, _, _, _| { k += 1; if k > 90 { None } else if k == 90 { Some(Some(f.clone())) } else { Some(None) } }); };
    s.plan.dir = work::usual(); go(&mut s, "install"); s.step = Step::Busy; let (_tx, rx) = channel(); s.rx = Some(rx); s.bar.jump(0.55); go(&mut s, "busy"); s.step = Step::Done; go(&mut s, "done"); s.step = Step::Failed("Windows would not write C:\\Kelp\\Kelp.exe. Access is denied.".into()); go(&mut s, "failed"); s.off = true; s.step = Step::Ask; go(&mut s, "remove"); s.step = Step::Done; go(&mut s, "removed");
}
