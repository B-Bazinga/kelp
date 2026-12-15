//! Runs an agent as a child process and speaks the Agent Client Protocol with it.
use crate::bus::{Bus, Event};
use kelp_core::{acp::{Client, Happened}, agents::Agent};
use serde_json::Value;
use std::{io::{BufRead, BufReader, Write}, os::windows::process::CommandExt, process::{Child, ChildStdin, Command, Stdio}};

pub enum Said { Line(Value), Ended }
/// How each agent is started, and whether the first start downloads its official adapter.
pub fn command(a: Agent) -> Option<(&'static str, bool)> { Some(match a { Agent::Claude => ("npx -y @agentclientprotocol/claude-agent-acp", true), Agent::Codex => ("npx -y @agentclientprotocol/codex-acp", true), Agent::Gemini => ("gemini --acp", false), Agent::OpenCode => ("opencode acp", false), Agent::Other => return None }) }
/// Looks for the agent's command on the path, the same way a terminal would.
pub fn installed(a: Agent) -> bool { let Some(p) = std::env::var_os("PATH") else { return false }; std::env::split_paths(&p).any(|d| ["exe", "cmd", "bat"].iter().any(|e| d.join(format!("{}.{e}", a.id())).is_file())) }

pub struct Live { pub id: u64, pub key: String, pub agent: Agent, pub talk: Client, child: Child, to: Option<ChildStdin> }
impl Live {
    pub fn start(id: u64, agent: Agent, folder: &str, task: &str, bus: &Bus) -> Result<Live, String> { let cmd = std::env::var("KELP_TEST_AGENT").ok().or(command(agent).map(|c| c.0.into())).ok_or("Kelp cannot start this agent.")?; Live::run(id, agent, &cmd, folder, task, bus) }
    fn run(id: u64, agent: Agent, cmd: &str, folder: &str, task: &str, bus: &Bus) -> Result<Live, String> {
        // `cmd` finds .cmd launchers, which is how npm installs these tools. The task never appears on the command line.
        let mut child = Command::new("cmd.exe").raw_arg(format!("/d /s /c \"{cmd}\"")).current_dir(folder).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(0x0800_0000).spawn().map_err(|e| format!("{} did not start: {e}", agent.name()))?;
        let out = child.stdout.take().unwrap(); let bus = bus.clone();
        let _ = std::thread::Builder::new().name("agent".into()).stack_size(256 * 1024).spawn(move || { for l in BufReader::new(out).lines() { let Ok(l) = l else { break }; if let Ok(v) = serde_json::from_str(&l) { bus.send(Event::Acp(id, Said::Line(v))); } } bus.send(Event::Acp(id, Said::Ended)); });
        let (talk, hello) = Client::new(folder, task); let mut l = Live { id, key: format!("acp:{id}"), agent, talk, to: child.stdin.take(), child }; l.send(hello); Ok(l)
    }
    pub fn send(&mut self, v: Vec<Value>) { if let Some(t) = &mut self.to { for m in v { if writeln!(t, "{m}").and_then(|_| t.flush()).is_err() { self.to = None; return; } } } }
    pub fn hear(&mut self, v: &Value, ask: u64) -> Vec<Happened> { let (out, h) = self.talk.read(v, ask); self.send(out); h }
}
impl Drop for Live {
    /// The agent runs under `cmd`, so end the whole family.
    fn drop(&mut self) { self.to = None; let _ = Command::new("taskkill").args(["/t", "/f", "/pid", &self.child.id().to_string()]).creation_flags(0x0800_0000).stdout(Stdio::null()).stderr(Stdio::null()).status(); let _ = self.child.wait(); }
}
