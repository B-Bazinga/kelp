//! The `kelp` command. Coding agents run `kelp hook <agent>`; people can run the rest.
use std::io::{Read, Write};
use windows::Win32::{Foundation::{CloseHandle, HWND}, System::{Console::GetConsoleWindow, Diagnostics::ToolHelp::*}, UI::WindowsAndMessaging::{GetAncestor, IsWindowVisible, GA_ROOTOWNER}};

const HELP: &str = "kelp - talks to the Kelp island

  kelp open               open the island
  kelp pouch              open the Pouch, ready to pick from
  kelp snip               take a screenshot of a part of the screen
  kelp screenshot         take one of the whole screen
  kelp camera             open the camera
  kelp timer 25m tea      start a timer (also 1h30, 90s, at 17:30)
  kelp settings           open settings
  kelp quit               close Kelp
  kelp hook <agent>       used by claude, codex and gemini; reads an event from stdin";

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        Some("hook") => hook(a.get(1).map_or("other", String::as_str)),
        Some("open" | "pouch" | "snip" | "screenshot" | "camera" | "settings" | "quit" | "timer" | "ping") => {
            let Some(mut l) = kelp_link::call() else { eprintln!("Kelp is not running."); std::process::exit(1) };
            l.send(&serde_json::json!({ "command": a.join(" ") }).to_string()); match l.read().as_deref() { Some("ok") => {} Some(e) => { eprintln!("{e}"); std::process::exit(1) } None => std::process::exit(1) }
        }
        Some("--version" | "-V") => println!("kelp {}", env!("CARGO_PKG_VERSION")),
        _ => println!("{HELP}"),
    }
}

/// Never gets in the way: if anything is wrong, it prints nothing and the agent carries on as if Kelp were not there.
fn hook(agent: &str) {
    let mut b = vec![]; if std::io::stdin().take(4 << 20).read_to_end(&mut b).is_err() { return; }
    let Ok(mut v) = serde_json::from_slice::<serde_json::Value>(&b) else { return }; let Some(m) = v.as_object_mut() else { return };
    // Kelp has no use for tool output, which can be large and private.
    for k in ["tool_response", "transcript_path", "background_tasks", "session_crons"] { m.remove(k); }
    let asks = m.get("hook_event_name").is_some_and(|e| e == "PermissionRequest"); let Some(mut l) = kelp_link::call() else { return };
    if !l.send(&serde_json::json!({ "agent": agent, "pids": parents(), "window": window(), "event": v }).to_string()) || !asks { return; }
    if let Some(answer) = l.read().filter(|a| a.starts_with('{')) { let _ = std::io::stdout().write_all(answer.as_bytes()); }
}
/// Terminals own the hidden console window of the programs inside them.
fn window() -> isize { unsafe { let c = GetConsoleWindow(); if c.is_invalid() { return 0; } let o = GetAncestor(c, GA_ROOTOWNER); if o != HWND::default() && IsWindowVisible(o).as_bool() { o.0 as isize } else { 0 } } }
fn parents() -> Vec<u32> {
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return vec![] }; let mut all = std::collections::HashMap::new(); let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(s, &mut e).is_ok(); while ok { all.insert(e.th32ProcessID, e.th32ParentProcessID); ok = Process32NextW(s, &mut e).is_ok(); } let _ = CloseHandle(s);
        let mut out = vec![]; let mut p = std::process::id(); while let Some(n) = all.get(&p).copied() { if n == 0 || out.contains(&n) || out.len() > 12 { break; } out.push(n); p = n; } out
    }
}
