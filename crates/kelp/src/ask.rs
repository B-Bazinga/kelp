//! Asks the agents that are already on this PC: how much of their plan is left, and for a new widget.
//! Kelp only runs their own programs. It never reads their keys, and the answers stay here.
use crate::{bus::{Bus, Event}, sys};
use kelp_core::{agents::Agent, widget::{self, Widget}};
use serde_json::{json, Value};
use std::{io::{BufRead, BufReader, Read, Write}, os::windows::process::CommandExt, process::{Child, Command, Stdio}, sync::mpsc::channel, time::{Duration, Instant}};

/// One allowance of a plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Meter { pub name: String, /** From 0 to 100. */ pub used: f32, /** When it fills up again, in ms since 1970. */ pub resets: Option<i64> }
pub type Answer = Result<Vec<Meter>, String>;

struct Family(Child);
impl Drop for Family { fn drop(&mut self) { let _ = Command::new("taskkill").args(["/t", "/f", "/pid", &self.0.id().to_string()]).creation_flags(0x0800_0000).stdout(Stdio::null()).stderr(Stdio::null()).status(); let _ = self.0.wait(); } }
/// Starts a command without a window, in an empty folder of Kelp's own, so that no project is ever in view.
fn start(cmd: &str) -> Option<Family> {
    let d = sys::home().join("quiet"); std::fs::create_dir_all(&d).ok()?;
    Command::new("cmd.exe").raw_arg(format!("/d /s /c \"{cmd}\"")).current_dir(d).env_remove("CLAUDECODE").env_remove("CLAUDE_CODE_ENTRYPOINT").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(0x0800_0000).spawn().ok().map(Family)
}
/// Runs a command to its end and returns what it printed.
fn run(cmd: &str, input: &str, secs: u64) -> Option<String> {
    let mut c = start(cmd)?; let mut i = c.0.stdin.take()?; let text = input.to_string(); std::thread::spawn(move || { let _ = i.write_all(text.as_bytes()); });
    let o = c.0.stdout.take()?; let (tx, rx) = channel(); std::thread::spawn(move || { let mut s = vec![]; let _ = o.take(8 << 20).read_to_end(&mut s); let _ = tx.send(String::from_utf8_lossy(&s).into_owned()); }); rx.recv_timeout(Duration::from_secs(secs)).ok()
}
/// Tests never ask the real ones.
fn program(test: &str, real: &str) -> String { std::env::var(test).unwrap_or_else(|_| if sys::hands_off() { "rem".into() } else { real.into() }) }
/// Claude Code without tools, settings, servers or a saved session: it can only answer.
fn claude(more: &str) -> String { let c = program("KELP_TEST_CLAUDE", "claude"); format!("{c} -p --tools \"\" --setting-sources \"\" --strict-mcp-config --no-session-persistence {more}") }

// ---------------------------------------------------------------- how much is left
pub fn quota(bus: &Bus, a: Agent) { let bus = bus.clone(); let _ = std::thread::Builder::new().name("quota".into()).spawn(move || { let r = match a { Agent::Claude => claude_quota(), Agent::Codex => codex_quota(), _ => Err(String::new()) }; bus.send(Event::Quota(a, r)); }); }
/// `/usage` is a command of Claude Code itself. It costs nothing and asks no model. Should an old version not know it, the smallest model answers.
fn claude_quota() -> Answer {
    let out = run(&claude("--model haiku --output-format stream-json --verbose"), "/usage", 40).ok_or("Claude Code did not answer.")?; read_claude(&out).ok_or("Claude Code did not say. It only knows with a Claude plan.".into())
}
fn read_claude(out: &str) -> Option<Vec<Meter>> {
    fn find(v: &Value) -> Option<&Value> { match v { Value::Object(o) => o.get("rate_limits").filter(|r| r["limits"].is_array()).or_else(|| o.values().find_map(find)), Value::Array(a) => a.iter().find_map(find), _ => None } }
    let m: Vec<Meter> = out.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).find_map(|v| find(&v).cloned())?["limits"].as_array()?.iter().filter_map(|l| {
        let k = l["kind"].as_str()?; let of = l["scope"]["model"]["display_name"].as_str().or(l["scope"].as_str()); if k == "weekly_" { return None; } let name = match k { "" => return None, "session" => "Session".to_string(), "weekly_all" => "Week".into(), k => of.map_or_else(|| { let s = k.trim_start_matches("weekly_").replace('_', " "); s[..1].to_uppercase() + &s[1..] }, |m| format!("Week, {m}")) };
        Some(Meter { name, used: (l["percent"].as_f64()? as f32).clamp(0.0, 100.0), resets: l["resets_at"].as_str().and_then(when) }) }).collect(); (!m.is_empty()).then_some(m)
}
/// 2026-12-17T14:00:00+00:00 in ms since 1970.
fn when(s: &str) -> Option<i64> { let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok(); let d = kelp_core::widget::days_since(s)? as i64; let off = match s.rfind(['+', '-']).filter(|i| *i > 10) { Some(i) => { let z = n(i + 1, i + 3)? * 60 + n(i + 4, i + 6)?; if s.as_bytes()[i] == b'-' { -z } else { z } } None => 0 }; Some(((d * 24 + n(11, 13)?) * 3600 + (n(14, 16)? - off) * 60 + n(17, 19)?) * 1000) }
/// Codex answers the same question over its app server.
fn codex_quota() -> Answer {
    let cmd = program("KELP_TEST_CODEX", "codex app-server"); let no = || "Codex did not answer.".to_string(); let mut c = start(&cmd).ok_or_else(no)?; let mut to = c.0.stdin.take().ok_or_else(no)?; let out = c.0.stdout.take().ok_or_else(no)?; let (tx, rx) = channel();
    std::thread::spawn(move || for l in BufReader::new(out).lines() { let Ok(l) = l else { break }; if let Ok(v) = serde_json::from_str::<Value>(&l) { if tx.send(v).is_err() { break; } } });
    let mut say = |v: Value| writeln!(to, "{v}").and_then(|_| to.flush()).is_ok(); let end = Instant::now() + Duration::from_secs(30); say(json!({ "id": 1, "method": "initialize", "params": { "clientInfo": { "name": "kelp", "title": "Kelp", "version": env!("CARGO_PKG_VERSION") } } }));
    while let Ok(v) = rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
        if v["id"] == 1 { say(json!({ "method": "initialized" })); say(json!({ "id": 2, "method": "account/rateLimits/read" })); } else if v["id"] == 2 { if !v["error"].is_null() { return Err("Codex did not say. Sign in to it once.".into()); } return read_codex(&v["result"]).ok_or("This Codex plan has no limits to show.".into()); }
    } Err(no())
}
fn read_codex(v: &Value) -> Option<Vec<Meter>> {
    let r = &v["rateLimits"]; let m: Vec<Meter> = ["primary", "secondary"].iter().filter_map(|k| { let w = &r[k]; let min = w["windowDurationMins"].as_i64().unwrap_or(0); Some(Meter { name: match min { 0 => "Plan".into(), 1..=1439 => format!("{} hours", (min + 30) / 60), 1440..=9_000 => format!("{} days", min / 1440), 9_001..=20_000 => "Week".into(), _ => "Month".into() }, used: (w["usedPercent"].as_f64()? as f32).clamp(0.0, 100.0), resets: w["resetsAt"].as_i64().map(|s| s * 1000) }) }).collect(); (!m.is_empty()).then_some(m)
}

// ---------------------------------------------------------------- a new widget
pub const FORMAT: &str = include_str!("../../../widgets/FORMAT.md");
/// Everything a chat needs to know to write a widget.
pub fn lesson(want: &str) -> String { let like = |s: &str| serde_json::from_str::<Value>(s).map(|v| v.to_string()).unwrap_or_default(); format!("{FORMAT}\n## Two that work\n\n{}\n\n{}\n\n## Your task\n\nWrite one Kelp widget. Answer with the JSON object only, nothing before or after it. Check that every name is in `keep`, `let` or `fetch`, that nothing overlaps or leaves the 640 by 168, and that it looks finished on its first day. Use an address in `fetch` only if you are sure that it exists, is public and needs no key.\n\nThe widget: {want}\n", like(include_str!("../../../widgets/water.json")), like(include_str!("../../../widgets/github-stars.json"))) }
/// Asks Claude Code for a widget, or for a change to one. If the first try has a mistake, it hears about it once.
pub fn make(bus: &Bus, ticket: u64, want: String, was: Option<String>) {
    let bus = bus.clone(); let _ = std::thread::Builder::new().name("make".into()).spawn(move || {
        let mut ask = lesson(&match was { Some(w) => format!("change the one below. Keep its id and everything else as it is. The change: {want}\n\n{w}"), None => want }); let mut r = Err(String::new());
        for _ in 0..2 {
            let Some(out) = run(&claude("--model sonnet --output-format json --system-prompt \"You write Kelp widgets. Your whole answer is one JSON object.\""), &ask, 240) else { r = Err("Claude took too long. Try again, or ask for something smaller.".into()); break };
            let v: Value = serde_json::from_str(out.trim()).unwrap_or_default(); let Some(text) = v["result"].as_str().filter(|_| v["is_error"] != true) else { r = Err(v["result"].as_str().map_or("Claude Code did not answer. Check that claude works in a terminal.".into(), |s| kelp_core::short(s, 120))); break };
            match widget::find(text) { Ok(w) => { r = Ok(w); break; } Err(e) => { ask = format!("{ask}\nYour last answer was:\n\n{text}\n\nIt did not work: {e} Answer with the corrected JSON object only.\n"); r = Err(format!("Claude's widget had a mistake: {e}")); } }
        } bus.send(Event::Made(ticket, r.map(Box::new))); });
}
/// The widgets that came out since this version of Kelp.
pub fn library(bus: &Bus) { let bus = bus.clone(); let _ = std::thread::Builder::new().name("library".into()).spawn(move || { let v = crate::net::page("https://raw.githubusercontent.com/B-Bazinga/kelp/main/widgets/index.json").and_then(|v| v.as_array().map(|a| a.iter().filter_map(|w| Widget::read(w).ok()).collect::<Vec<_>>())); bus.send(Event::Library(v)); }); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_what_they_say() {
        let l = r#"{"type":"system"}
{"type":"assistant","usage_report":{"rate_limits":{"limits":[{"kind":"session","percent":59,"resets_at":"2026-12-17T14:00:00+00:00","scope":null},{"kind":"weekly_all","percent":22,"resets_at":"2026-12-23T18:00:00+00:00"},{"kind":"weekly_opus","percent":3,"resets_at":null}]}}}"#;
        let m = read_claude(l).unwrap(); assert_eq!(m[0], Meter { name: "Session".into(), used: 59.0, resets: Some(1_797_516_000_000) }); assert_eq!((m[1].name.as_str(), m[2].name.as_str(), m[2].resets), ("Week", "Opus", None)); assert!(read_claude("{}\nnot json").is_none());
        let c = read_codex(&json!({ "rateLimits": { "primary": { "usedPercent": 12, "windowDurationMins": 300, "resetsAt": 5 }, "secondary": { "usedPercent": 40, "windowDurationMins": 10080 } } })).unwrap(); assert_eq!((c[0].name.as_str(), c[0].resets, c[1].name.as_str()), ("5 hours", Some(5000), "Week")); assert!(read_codex(&json!({ "rateLimits": { "primary": null } })).is_none()); assert_eq!(when("2026-12-17T14:00:00+05:30"), Some(1_797_496_200_000));
    }
    #[test]
    fn the_lesson_is_whole() { let l = lesson("a moon"); assert!(l.contains("The widget: a moon") && l.contains("\"Water\"") && l.len() < 24_000, "{}", l.len()); assert!(!l.contains("ICONS")); }
    /// Has Claude make a widget for real, and keeps it in target/made.json.
    #[test]
    #[ignore]
    fn claude_makes_one() { let (bus, rx) = Bus::new(); let t = Instant::now(); make(&bus, 1, "how many weeks of summer are left, as a row of pixel suns that set one by one".into(), None); let Ok(Event::Made(1, r)) = rx.recv_timeout(Duration::from_secs(500)) else { panic!("no answer") }; let w = r.unwrap(); println!("{} in {:?}: {}", w.name, t.elapsed(), w.about); std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/made.json"), &w.source).unwrap(); }
    /// Asks the real programs on this PC.
    #[test]
    #[ignore]
    fn agents_answer() { println!("{:?}\n{:?}", claude_quota(), codex_quota()); }
}
