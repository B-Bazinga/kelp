//! Pictures of every view with made-up data, drawn without a window. `KelpApp --shots folder 1.5`, built with `--features demo`.
use crate::{app::{Kelp, Notice, Todo, ISLAND, SETTINGS}, bus::Weather, island::Pose, media::{Art, Player, Voice}, prefs, sys};
use kelp_core::{agents::{Agent, Ask, Choice, State}, lyrics::Line, pouch::{classify, Item, Kind as What}, settings::Motion, timers::Kind};
use kelp_ui::{host::rehearse, theme::FOAM, Key};

fn fresh() -> Kelp { let mut k = Kelp::new(); k.demo = true; k.motion = Motion::Full; k.power = sys::Power { percent: Some(82), plugged: false, saver: false }; k.mic = Some(true); k.todos = [("Send the invoice", false), ("Book train to Leeds", false), ("Water the plants", true)].map(|(t, d)| Todo { text: t.into(), done: d, day: 0 }).to_vec(); k.set.weather = true; k.set.city = "Monterey".into(); k.weather = Some(Weather { temp: 16.0, code: 45, high: 19.0, low: 12.0, night: false }); k }
fn song(k: &mut Kelp, playing: bool) {
    let px = kelp_ui::gfx::decode(include_bytes!("../../../assets/scenes/cover_low_tide.png"), 400).unwrap(); let now = sys::now();
    k.players = vec![Player { app: "Spotify.exe".into(), title: "Low Tide".into(), artist: "Marlow & the Kelp Beds".into(), playing, current: true, pos: 97_000, len: 214_000, at: now, rate: 1.0, can_seek: true, can_next: true, can_prev: true, video: false, art: Some(Art::new(77, px)) }];
    k.lyrics = (k.song(), vec![Line { at: 80_000, text: "Out where the water goes".into() }, Line { at: 95_000, text: "Hold on to what holds you".into() }, Line { at: 120_000, text: "Let the rest drift".into() }]);
}
fn agents(k: &mut Kelp) {
    let now = sys::now(); let s = k.agents.open("claude:1", Agent::Claude, "D:\\work\\paperboat", now); s.state = State::Waiting; s.ask = Some(Ask { id: 5, title: "Run a command in paperboat".into(), detail: "npm run db:migrate -- --env staging".into(), choices: vec![Choice { id: "y".into(), label: "Allow".into(), yes: true }, Choice { id: "n".into(), label: "Deny".into(), yes: false }] }); k.isle.windows.insert("claude:1".into(), (0, vec![1]));
    let s = k.agents.open("codex:1", Agent::Codex, "D:\\work\\tidepool", now); s.state = State::Working; s.summary = "Editing src/router.ts".into(); let s = k.agents.open("gemini:1", Agent::Gemini, "D:\\work\\notes", now - 200_000); s.state = State::Done; s.summary = "Wrote the release notes".into();
}
fn pouch(k: &mut Kelp) {
    let art = format!("{}/../../assets/scenes/cove.png", env!("CARGO_MANIFEST_DIR")); let t = |s: &str| Item { kind: classify(s), text: s.into(), ..Default::default() }; let f = |v: &[&str]| Item { kind: What::Files, files: v.iter().map(|s| s.to_string()).collect(), ..Default::default() };
    for i in [f(&[&art]), t("#e0b94a"), f(&["C:\\x\\Contract draft.pdf"]), t("const tide = (t) => Math.sin(t / 620) * 4;\nrequestAnimationFrame(draw);"), t("https://github.com/rust-lang/rust"), t("Call the harbour office about the mooring before Friday, and ask about the winter rate."), f(&["C:\\a\\one.txt", "C:\\a\\two.txt"])] { k.pouch.add(Item { at: sys::now(), ..i }); }
}
/// With `KELP_SHOTS_CLEAR` set there is nothing behind the island, so the website can put its pictures on a painting.
pub fn shots(dir: &str, scale: f32) {
    let back = std::env::var_os("KELP_SHOTS_CLEAR").is_none().then_some(FOAM);
    std::fs::create_dir_all(dir).unwrap(); let d = dir.to_string();
    let go = |k: &mut Kelp, win: &'static str, name: &str, n: u32, wh: (f32, f32), f: &mut dyn FnMut(u32, &mut kelp_ui::Input, &mut Kelp)| { let d = format!("{d}/{name}.png"); rehearse(k, win, wh.0, wh.1, scale, back, &mut |i, inp, a, _| { f(i, inp, a.any().downcast_mut::<Kelp>().unwrap()); if i > n { None } else if i == n { Some(Some(d.clone())) } else { Some(None) } }); };
    let isle = (crate::island::W, crate::island::H); let idle: &mut dyn FnMut(u32, &mut kelp_ui::Input, &mut Kelp) = &mut |_, _, _| (); let mut k = fresh();
    go(&mut k, ISLAND, "pill-rest", 90, isle, idle); k.set.pebble = false; go(&mut k, ISLAND, "pill-rest-plain", 90, isle, idle);
    let mut k = fresh(); song(&mut k, true); go(&mut k, ISLAND, "pill-music", 90, isle, idle); k.timers.start(Kind::Focus, "Focus", 25 * 60_000, sys::now() - 400_000); go(&mut k, ISLAND, "pill-split", 90, isle, idle);
    let mut k = fresh(); agents(&mut k); go(&mut k, ISLAND, "pill-waiting", 90, isle, idle); k.agents.close("claude:1"); go(&mut k, ISLAND, "pill-working", 90, isle, idle);
    let mut k = fresh(); k.notice = Some(Notice { text: "Tea is done".into(), detail: String::new(), icon: &kelp_ui::icons::TIMER, secs: 9.0, pose: Pose::Celebrate, until: 1e9, tab: 2, good: true, alarm: true }); go(&mut k, ISLAND, "pill-done", 90, isle, idle); let mut k = fresh(); k.drag = true; go(&mut k, ISLAND, "pill-drop", 90, isle, idle);
    let mut k = fresh(); k.notify(crate::notes::From::Capture, "Screenshot saved", "In the Pouch and Pictures", Pose::Celebrate, true, 1); k.notice.as_mut().unwrap().until = 1e9; go(&mut k, ISLAND, "pill-note", 90, isle, idle);
    let mut k = fresh(); k.anchor.free = true; song(&mut k, true); go(&mut k, ISLAND, "pill-free", 90, isle, idle); go(&mut k, ISLAND, "open-free", 110, isle, &mut |i, _, k| if i == 1 { k.open(0, 0.0) });
    let mut k = fresh(); go(&mut k, ISLAND, "tab-shot", 110, isle, &mut |i, _, k| if i == 1 { k.open(5, 0.0) }); go(&mut k, ISLAND, "empty-notes", 60, isle, &mut |i, _, k| if i == 1 { k.isle.turn(6) }); for (f, a, b, g) in [(crate::notes::From::Timer, "Tea is done", "", true), (crate::notes::From::Agent(Agent::Claude), "Claude is done", "in paperboat", true), (crate::notes::From::Battery, "14% battery left", "Plug in soon", false), (crate::notes::From::Capture, "Screenshot saved", "In the Pouch and Pictures", true)] { k.note(f, a, b, g, 1); } go(&mut k, ISLAND, "tab-notes", 60, isle, idle); k.isle.leaving = Some(1e9); go(&mut k, ISLAND, "tab-leave", 60, isle, idle);
    // Opening, frame by frame.
    let mut k = fresh(); song(&mut k, true); for n in [4u32, 8, 14, 24] { let mut k2 = fresh(); song(&mut k2, true); go(&mut k2, ISLAND, &format!("open-{n:02}"), 60 + n, isle, &mut |i, _, k| if i == 60 { k.open(0, i as f64 / 60.0) }); }
    for (tab, name) in [(0, "now"), (1, "pouch"), (2, "time"), (3, "agents"), (4, "home")] { for viz in if tab == 0 { 0..3 } else { 0..1 } { let mut k = fresh(); song(&mut k, true); agents(&mut k); pouch(&mut k); k.timers.start(Kind::Focus, "Focus", 25 * 60_000, sys::now() - 400_000); k.timers.start(Kind::Countdown, "Tea", 4 * 60_000, sys::now() - 80_000); k.timers.start(Kind::Alarm, "Call Mara", 3_000_000, sys::now()); k.isle.viz = viz; go(&mut k, ISLAND, &if tab == 0 { format!("tab-{name}-{viz}") } else { format!("tab-{name}") }, 110, isle, &mut |i, _, k| if i == 1 { k.open(tab, 0.0) }); } }
    // Other things that make sound.
    let art = |b: &[u8], x, y, w, h, id| Some(Art::new(id, kelp_ui::gfx::decode(b, 960).unwrap().crop(x, y, w, h).unbarred())); let forest = include_bytes!("../../../assets/scenes/forest.png"); let cove = include_bytes!("../../../assets/scenes/cove_clear.png");
    for name in ["video", "podcast", "two", "paused", "mixer", "voices", "bare"] {
        let mut k = fresh(); song(&mut k, true); let mut p = k.players[0].clone(); k.lyrics = Default::default(); k.voices = [("Brave", 0.8, false), ("Discord", 0.45, false), ("Spotify", 1.0, true)].map(|(n, v, m)| Voice { name: n.into(), pid: 9, pids: vec![9], volume: v, muted: m }).to_vec(); k.isle.loud = Some(0.6);
        match name { "video" => { p.app = "Brave".into(); p.title = "Kelp forest, live camera".into(); p.artist = "Bay Aquarium".into(); p.len = 0; p.video = true; p.art = art(forest, 100, 100, 320, 180, 5); k.players = vec![p]; } "podcast" => { p.app = "Podcasts".into(); p.title = "Why otters hold hands when they sleep at sea".into(); p.artist = "Small Wonders, episode 12".into(); p.pos = 1_290_000; p.len = 2_712_000; p.art = art(cove, 56, 100, 200, 200, 6); k.players = vec![p]; } "two" => { let mut q = p.clone(); q.app = "Brave".into(); q.playing = false; k.players.push(q); song(&mut k, true); let q = Player { app: "Brave".into(), playing: false, ..k.players[0].clone() }; k.players.push(q); } "paused" => k.players[0].playing = false, "bare" => k.players[0].art = None, "voices" => k.players.clear(), _ => {} }
        go(&mut k, ISLAND, &format!("now-{name}"), 150, isle, &mut |i, _, k| { if i == 1 { k.open(0, 0.0); } if i == 60 && name == "mixer" { k.isle.mixer = true; } });
    }
    for (i, th) in kelp_core::settings::Theme::ALL.into_iter().enumerate() { let mut k = fresh(); k.set.theme = th; song(&mut k, true); k.isle.viz = 0; k.set.viz = kelp_core::settings::Viz::Ring; k.players[0].app = ["Spotify", "Brave", "Chrome", "MSEdge", "Brave"][i].into(); let a = k.players[0].app.clone(); if let Some(l) = sys::logo(&a, 64) { k.logos.insert(a, Some((900 + i as u64, l))); } go(&mut k, ISLAND, &format!("scene-{i}"), 220, isle, &mut |i, _, k| if i == 1 { k.open(0, 0.0) }); if i == 1 { k.timers.list.clear(); go(&mut k, ISLAND, "pill-brave", 190, isle, &mut |i, _, k| if i == 1 { k.shut(true) }); } }
    for (tab, name) in [(0, "now"), (1, "pouch"), (2, "time"), (3, "agents"), (4, "home")] { let mut k = fresh(); k.set.weather = false; k.todos.clear(); k.pouch.items.clear(); go(&mut k, ISLAND, &format!("empty-{name}"), 110, isle, &mut |i, _, k| if i == 1 { k.open(tab, 0.0) }); }
    let mut k = fresh(); agents(&mut k); k.isle.agent = Some("codex:1".into()); go(&mut k, ISLAND, "agent-working", 110, isle, &mut |i, _, k| if i == 1 { k.open(3, 0.0) }); k.isle.new_agent = true; k.isle.folder = "D:\\work\\paperboat".into(); go(&mut k, ISLAND, "agent-new", 110, isle, idle);
    let mut k = fresh(); pouch(&mut k); go(&mut k, ISLAND, "pouch-hover", 130, isle, &mut |i, inp, k| { if i == 1 { k.open(1, 0.0) } if i == 60 { inp.mouse = Some((210.0, 140.0)); } });
    let mut k = fresh(); go(&mut k, prefs::WELCOME, "welcome", 90, (720.0, 560.0), idle); k.set.pebble = false; go(&mut k, prefs::WELCOME, "welcome-plain", 150, (720.0, 560.0), idle);
    for i in 0..9 { let mut k = fresh(); song(&mut k, true); pouch(&mut k); k.prefs.page = i; go(&mut k, SETTINGS, &format!("set-{i}"), 60, (980.0, 660.0), idle); }
    let mut k = fresh(); k.prefs.page = 6; go(&mut k, SETTINGS, "set-4-change", 60, (980.0, 660.0), &mut |i, inp, _| { if i == 20 { inp.mouse = Some((890.0, 190.0)); inp.down = true; inp.pressed = true; } if i == 22 { inp.down = false; inp.released = true; } let _ = Key::Escape; });
}
/// How long one frame of each view takes to draw, written to a file.
pub fn bench(to: &str) {
    let mut out = String::new();
    for scale in [1.25f32, 2.0] { for (name, tab, viz) in [("rest", 9, 0), ("music pill", 8, 0), ("now, ring", 0, 0), ("now, tide", 0, 1), ("now, kelp", 0, 2), ("pouch", 1, 0), ("time", 2, 0), ("agents", 3, 0), ("home", 4, 0)] {
        let mut k = fresh(); if tab != 9 { song(&mut k, true); } if tab < 8 { agents(&mut k); pouch(&mut k); k.timers.start(Kind::Focus, "Focus", 1_500_000, sys::now()); } k.isle.viz = viz; let mut at = std::time::Instant::now(); let mut v = vec![]; let spent = busy();
        rehearse(&mut k, ISLAND, crate::island::W, crate::island::H, scale, None, &mut |i, _, a, _| { if i == 1 && tab < 8 { a.any().downcast_mut::<Kelp>().unwrap().open(tab, 0.0); } if i > 60 { v.push(at.elapsed().as_secs_f64() * 1000.0); } at = std::time::Instant::now(); if i > 360 { None } else { Some(None) } });
        v.sort_by(f64::total_cmp); out += &format!("{scale:<5} {name:<12} middle {:>5.2} ms   slowest 1% {:>5.2} ms   processor {:>5.2} ms\n", v[v.len() / 2], v[v.len() * 99 / 100], (busy() - spent) / 360.0);
    } } std::fs::write(to, out).unwrap();
}
/// Processor time used by every thread so far, in ms.
fn busy() -> f64 { use windows::Win32::{Foundation::FILETIME, System::Threading::*}; let mut t = [FILETIME::default(); 4]; let [a, b, c, d] = &mut t; unsafe { let _ = GetProcessTimes(GetCurrentProcess(), a, b, c, d); } let n = |f: &FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 10_000.0; n(&t[2]) + n(&t[3]) }
