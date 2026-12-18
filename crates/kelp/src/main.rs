//! Kelp: a small island at the top of the screen for music, files, timers and coding agents.
#![windows_subsystem = "windows"]
#![allow(clippy::too_many_arguments)]
mod acp;
mod app;
mod ask;
mod bus;
mod cam;
mod clip;
#[cfg(any(test, feature = "demo"))]
#[cfg_attr(not(feature = "demo"), allow(dead_code))]
mod demo;
mod island;
mod keep;
mod media;
mod net;
mod panels;
mod notes;
mod own;
mod prefs;
mod snip;
mod sys;

use bus::{Bus, Event, Reply};
use kelp_core::agents::{answer, Agent};
use std::{sync::{atomic::{AtomicU64, Ordering::Relaxed}, mpsc::channel}, time::Duration};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); std::panic::set_hook(Box::new(crashed)); if args.iter().any(|a| a == "--again") { std::thread::sleep(Duration::from_millis(900)); } kelp_ui::host::init();
    #[cfg(feature = "demo")]
    if args.first().is_some_and(|a| a == "--shots") { return demo::shots(&args[1], args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1.0)); }
    #[cfg(feature = "demo")]
    if args.first().is_some_and(|a| a == "--bench") { return demo::bench(&args[1]); }
    let k = app::Kelp::new(); let bus = k.bus.clone();
    // Only one Kelp at a time. A second start opens the first one.
    if !kelp_link::serve(move |l| talk(l, &bus)) { if !args.iter().any(|a| a == "--quiet") { if let Some(mut l) = kelp_link::call() { l.send("{\"command\":\"open\"}"); l.read(); } } return; }
    let spec = k.spec(); kelp_ui::host::run(Box::new(k), move || { kelp_ui::host::open(app::ISLAND, spec, true); app::with(|k| k.begin()); }); kelp_ui::host::end()
}
/// Writes down what went wrong, and starts again, unless Kelp has only just started.
fn crashed(i: &std::panic::PanicHookInfo) {
    let what = i.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| i.payload().downcast_ref::<String>().cloned()).unwrap_or_default(); let at = i.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default(); let l = sys::local();
    sys::write("crash.txt", format!("Kelp {} stopped on {}-{:02}-{:02} at {:02}:{:02}:{:02}\n{at}\n{what}\n", env!("CARGO_PKG_VERSION"), l.y, l.mo, l.d, l.h, l.m, l.s).as_bytes());
    if !sys::hands_off() && kelp_ui::host::time() > 20.0 { if let Ok(e) = std::env::current_exe() { let _ = std::process::Command::new(e).args(["--quiet", "--again"]).spawn(); } }
}

/// One call from the helper.
fn talk(mut l: kelp_link::Line, bus: &Bus) {
    static ASK: AtomicU64 = AtomicU64::new(1);
    let Some(v) = l.read().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()) else { return };
    if let Some(c) = v["command"].as_str() { if let Some(t) = c.strip_prefix("timer ") { if kelp_core::timers::typed(t, sys::local().day_ms()).is_none() { l.send("Try: kelp timer 25m tea"); return; } } bus.send(Event::Command(c.into())); l.send("ok"); return; }
    let Some(a) = v["agent"].as_str() else { return }; let agent = Agent::from_id(a); let pids = v["pids"].as_array().map(|p| p.iter().filter_map(|x| x.as_u64().map(|x| x as u32)).collect()).unwrap_or_default(); let window = v["window"].as_i64().unwrap_or(0) as isize; let e = v["event"].clone();
    if e["hook_event_name"] != "PermissionRequest" { bus.send(Event::Hook(agent, e, pids, window, None, 0)); return; }
    let (tx, rx) = channel(); let ask = ASK.fetch_add(1, Relaxed); bus.send(Event::Hook(agent, e, pids, window, Some(tx), ask));
    loop { match rx.recv_timeout(Duration::from_millis(400)) {
        Ok(r) => { l.send(&match r { Reply::Yes => answer(true), Reply::No => answer(false), Reply::Terminal => "pass".into() }); return; }
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => if !l.alive() { bus.send(Event::HookGone(ask)); return; }, Err(_) => { l.send("pass"); return; }
    } }
}
