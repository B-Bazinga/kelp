//! Coding agents: what each session is doing, and what it is asking.
//! Two roads lead here: hooks from agents already open in a terminal, and ACP for sessions Kelp starts.
use serde_json::{json, Map, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Agent { Claude, Codex, Gemini, OpenCode, Other }
impl Agent {
    pub const ALL: [Agent; 4] = [Agent::Claude, Agent::Codex, Agent::Gemini, Agent::OpenCode];
    pub fn from_id(s: &str) -> Agent { Agent::ALL.into_iter().find(|a| a.id() == s).unwrap_or(Agent::Other) }
    pub fn id(self) -> &'static str { match self { Agent::Claude => "claude", Agent::Codex => "codex", Agent::Gemini => "gemini", Agent::OpenCode => "opencode", Agent::Other => "other" } }
    pub fn name(self) -> &'static str { match self { Agent::Claude => "Claude Code", Agent::Codex => "Codex", Agent::Gemini => "Gemini CLI", Agent::OpenCode => "OpenCode", Agent::Other => "Terminal" } }
    pub fn short(self) -> &'static str { match self { Agent::Claude => "Claude", Agent::Gemini => "Gemini", a => a.name() } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State { Thinking, Working, Waiting, Done, Error }
impl State { pub fn word(self) -> &'static str { match self { State::Thinking => "Thinking", State::Working => "Working", State::Waiting => "Needs an answer", State::Done => "Done", State::Error => "Stopped with an error" } } }

#[derive(Clone, Debug, PartialEq)]
pub struct Choice { pub id: String, pub label: String, pub yes: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct Ask { pub id: u64, pub title: String, pub detail: String, pub choices: Vec<Choice> }

#[derive(Clone, Debug)]
pub struct Session {
    pub key: String, pub agent: Agent, pub folder: String, pub state: State, pub summary: String, pub since: i64, pub touched: i64,
    pub ask: Option<Ask>,
    /// Started by Kelp over ACP, so it can be typed to and stopped.
    pub ours: bool,
    /// The terminal process to bring forward.
    pub pid: u32,
    pub helpers: u32,
    /// When a question was last answered. The notice about it can arrive later than the answer.
    pub answered: i64,
}

#[derive(Default)]
pub struct Agents { pub list: Vec<Session> }

/// What the app should do after an event.
#[derive(Debug, PartialEq)]
pub enum After { Nothing, Asked, Finished, Failed }

impl Agents {
    pub fn get(&mut self, key: &str) -> Option<&mut Session> { self.list.iter_mut().find(|s| s.key == key) }
    pub fn open(&mut self, key: &str, agent: Agent, folder: &str, now: i64) -> &mut Session {
        let i = self.list.iter().position(|s| s.key == key).unwrap_or_else(|| {
            self.list.push(Session { key: key.into(), agent, folder: folder_name(folder), state: State::Done, summary: "Ready".into(), since: now, touched: now, ask: None, ours: false, pid: 0, helpers: 0, answered: -1 << 40 });
            self.list.len() - 1
        });
        let s = &mut self.list[i]; s.touched = now; s
    }
    pub fn close(&mut self, key: &str) { self.list.retain(|s| s.key != key); }
    /// Forgets sessions nobody has heard from. A crashed terminal never says goodbye.
    pub fn tidy(&mut self, now: i64) { self.list.retain(|s| s.ours || s.ask.is_some() || now - s.touched < if s.state == State::Done { 30 * 60_000 } else { 3 * 3_600_000 }); }
    pub fn answered(&mut self, ask: u64, now: i64) { for s in &mut self.list { if s.ask.as_ref().is_some_and(|a| a.id == ask) { s.ask = None; s.state = State::Working; s.since = now; s.answered = now; s.touched = now; } } }
    /// Waiting first, then busy, then the most recent.
    pub fn sorted(&self) -> Vec<&Session> { let mut v: Vec<_> = self.list.iter().collect(); v.sort_by_key(|s| (match s.state { State::Waiting => 0, State::Error => 1, State::Working | State::Thinking => 2, State::Done => 3 }, -s.touched)); v }
    pub fn waiting(&self) -> Option<&Session> { self.list.iter().filter(|s| s.ask.is_some()).min_by_key(|s| s.since).or_else(|| self.list.iter().find(|s| s.state == State::Waiting)) }
    pub fn working(&self) -> Option<&Session> { self.list.iter().filter(|s| matches!(s.state, State::Working | State::Thinking)).max_by_key(|s| s.touched) }

    /// Reads one hook event. `ask` is the number to give a permission request, if this is one.
    pub fn hook(&mut self, agent: Agent, v: &Value, pid: u32, ask: u64, now: i64) -> After {
        let str = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("");
        let (event, id) = (str("hook_event_name"), str("session_id"));
        if event.is_empty() || id.is_empty() { return After::Nothing; }
        let key = format!("{}:{id}", agent.id());
        if event == "SessionEnd" { self.close(&key); return After::Nothing; }
        let tool = describe(str("tool_name"), v.get("tool_input").unwrap_or(&Value::Null));
        let prompt = crate::short(str("prompt"), 120); let last = crate::short(str("last_assistant_message"), 160); let last = if last.is_empty() { crate::short(str("prompt_response"), 160) } else { last };
        let (kind, message) = (str("notification_type").to_string(), crate::short(str("message"), 160));
        let s = self.open(&key, agent, str("cwd"), now); if pid != 0 { s.pid = pid; }
        let was = s.state;
        let after = match event {
            "SessionStart" => { s.state = State::Done; s.summary = "Ready".into(); After::Nothing }
            "UserPromptSubmit" | "BeforeAgent" => { s.state = State::Thinking; s.summary = if prompt.is_empty() { "Thinking".into() } else { prompt }; s.ask = None; s.helpers = 0; After::Nothing }
            "PreToolUse" | "BeforeTool" => { s.state = State::Working; s.summary = tool.0; s.ask = None; After::Nothing }
            "PostToolUse" | "AfterTool" => { s.state = State::Thinking; s.ask = None; After::Nothing }
            "PermissionRequest" => {
                s.state = State::Waiting; s.summary = tool.0.clone();
                s.ask = Some(Ask { id: ask, title: tool.0, detail: tool.1, choices: vec![Choice { id: "allow".into(), label: "Allow once".into(), yes: true }, Choice { id: "deny".into(), label: "Deny".into(), yes: false }] });
                After::Asked
            }
            // Only notifications that really need a person. An idle prompt is just a finished turn.
            "Notification" if matches!(kind.as_str(), "permission_prompt" | "elicitation_dialog" | "agent_needs_input" | "ToolPermission") => { if s.ask.is_some() || now - s.answered < 15_000 { return After::Nothing; } s.state = State::Waiting; s.summary = message; if was == State::Waiting { After::Nothing } else { After::Asked } }
            "SubagentStart" => { s.helpers += 1; After::Nothing }
            "SubagentStop" => { s.helpers = s.helpers.saturating_sub(1); After::Nothing }
            "Stop" | "AfterAgent" => { s.state = State::Done; s.ask = None; s.helpers = 0; s.summary = if last.is_empty() { "Finished".into() } else { last }; if was == State::Done { After::Nothing } else { After::Finished } }
            "Interrupt" => { s.state = State::Done; s.ask = None; s.summary = "Stopped".into(); After::Nothing }
            _ => After::Nothing,
        };
        // One turn is one stretch of work. Going from tool to thought and back does not start the clock again.
        let busy = |s: State| matches!(s, State::Working | State::Thinking);
        if s.state != was && !(busy(s.state) && busy(was)) || event == "UserPromptSubmit" || event == "BeforeAgent" { s.since = now; }
        after
    }
}

pub fn folder_name(p: &str) -> String { p.rsplit(['\\', '/']).find(|x| !x.is_empty()).unwrap_or(p).to_string() }

/// A short sentence for a tool call, and the exact thing it will touch.
pub fn describe(tool: &str, input: &Value) -> (String, String) {
    let s = |k: &str| input.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let path = [s("file_path"), s("path"), s("notebook_path"), s("absolute_path")].into_iter().find(|p| !p.is_empty()).unwrap_or_default();
    let command = match input.get("command") { Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" "), _ => s("command") };
    let what = s("description");
    match tool {
        "Bash" | "PowerShell" | "shell" | "run_shell_command" | "exec_command" => (if what.is_empty() { "Run a command".into() } else { what }, command),
        "Edit" | "MultiEdit" | "Write" | "NotebookEdit" | "write_file" | "replace" | "apply_patch" => (if path.is_empty() { "Change files".into() } else { format!("{} {}", if matches!(tool, "Write" | "write_file") { "Write" } else { "Edit" }, folder_name(&path)) }, if path.is_empty() { command } else { path }),
        "Read" | "read_file" => (format!("Read {}", folder_name(&path)), path),
        "Grep" | "Glob" | "grep_search" | "glob" => ("Search the files".into(), s("pattern")),
        "WebFetch" | "web_fetch" => ("Open a web page".into(), s("url")),
        "WebSearch" | "google_web_search" => ("Search the web".into(), s("query")),
        "Task" | "Agent" => (if what.is_empty() { "Start a helper".into() } else { what }, String::new()),
        "ExitPlanMode" => ("Approve the plan".into(), crate::short(&s("plan"), 400)),
        "AskUserQuestion" => ("Asks a question in the terminal".into(), input["questions"][0]["question"].as_str().unwrap_or("").into()),
        "" => ("Working".into(), String::new()),
        t => { let t = t.rsplit("__").next().unwrap_or(t).replace('_', " "); (format!("Use {t}"), if input.is_null() || input.as_object().is_some_and(Map::is_empty) { String::new() } else { input.to_string() }) }
    }
}

/// Questions a plain yes cannot answer. These stay in the terminal.
pub fn needs_terminal(tool: &str) -> bool { matches!(tool, "AskUserQuestion" | "ExitPlanMode") }

/// What a permission hook prints. Nothing at all means "ask in the terminal as usual".
pub fn answer(yes: bool) -> String {
    let d = if yes { json!({"behavior": "allow"}) } else { json!({"behavior": "deny", "message": "Denied from Kelp."}) };
    json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": d}}).to_string()
}

// ---------------------------------------------------------------- settings files of the agents

const MARK: &str = "kelp.exe";
fn events(a: Agent) -> &'static [&'static str] {
    match a {
        Agent::Claude => &["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "PermissionRequest", "Notification", "SubagentStart", "SubagentStop", "Stop", "SessionEnd"],
        Agent::Codex => &["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "PermissionRequest", "SubagentStart", "SubagentStop", "Stop", "Interrupt", "SessionEnd"],
        Agent::Gemini => &["SessionStart", "BeforeAgent", "BeforeTool", "AfterTool", "Notification", "AfterAgent", "SessionEnd"],
        _ => &[],
    }
}
pub fn has_hooks(a: Agent) -> bool { !events(a).is_empty() }
fn ours(group: &Value, agent: Agent) -> bool { group["hooks"].as_array().is_some_and(|h| h.iter().any(|x| { let c = format!("{} {}", x["command"].as_str().unwrap_or(""), x["args"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")).unwrap_or_default()).to_lowercase(); c.contains(MARK) && c.contains(&format!("hook {}", agent.id())) })) }

pub fn connected(text: &str, agent: Agent) -> bool { serde_json::from_str::<Value>(text).ok().and_then(|v| v["hooks"].as_object().map(|h| h.values().filter_map(Value::as_array).flatten().any(|g| ours(g, agent)))).unwrap_or(false) }

/// Adds Kelp's hooks and leaves everything else alone. Fails instead of guessing if the file is not plain JSON.
pub fn connect(text: &str, agent: Agent, exe: &str) -> Result<String, String> {
    let mut v = clean(text, agent)?;
    let root = v.as_object_mut().ok_or("The settings file is not in a form Kelp can change safely.")?;
    let hooks = root.entry("hooks").or_insert_with(|| json!({})).as_object_mut().ok_or("The hooks section is not in a form Kelp can change safely.")?;
    for e in events(agent) {
        let wait = if *e == "PermissionRequest" { 600 } else { 5 };
        let h = match agent {
            Agent::Claude => json!({"type": "command", "command": exe, "args": ["hook", "claude"], "timeout": wait}),
            Agent::Gemini => json!({"name": "kelp", "type": "command", "command": shell(exe, "& ", "gemini"), "timeout": wait * 1000}),
            _ => json!({"type": "command", "command": shell(exe, "", agent.id()), "timeout": wait}),
        };
        hooks.entry(*e).or_insert_with(|| json!([])).as_array_mut().ok_or_else(|| format!("The {e} section is not a list."))?.push(json!({"hooks": [h]}));
    }
    Ok(serde_json::to_string_pretty(&v).unwrap() + "\n")
}
/// The settings file each agent reads its hooks from.
pub fn config(a: Agent) -> std::path::PathBuf {
    let home = std::path::PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()); let at = |v: &str, d: &str| std::env::var_os(v).map(std::path::PathBuf::from).unwrap_or_else(|| home.join(d));
    match a { Agent::Claude => at("CLAUDE_CONFIG_DIR", ".claude").join("settings.json"), Agent::Codex => at("CODEX_HOME", ".codex").join("hooks.json"), _ => home.join(".gemini").join("settings.json") }
}
/// Without quotes the same line works in cmd and PowerShell, so quote only a path with a space in it.
fn shell(exe: &str, call: &str, agent: &str) -> String { if exe.contains(' ') { format!("{call}\"{exe}\" hook {agent}") } else { format!("{exe} hook {agent}") } }
pub fn disconnect(text: &str, agent: Agent) -> Result<String, String> { Ok(serde_json::to_string_pretty(&clean(text, agent)?).unwrap() + "\n") }
fn clean(text: &str, agent: Agent) -> Result<Value, String> {
    let t = text.trim_start_matches('\u{feff}');
    let mut v: Value = if t.trim().is_empty() { json!({}) } else { serde_json::from_str(t).map_err(|e| format!("The settings file is not plain JSON, so Kelp left it alone ({e})."))? };
    if let Some(h) = v.get_mut("hooks").and_then(Value::as_object_mut) {
        for g in h.values_mut() { if let Some(a) = g.as_array_mut() { a.retain(|g| !ours(g, agent)); } }
        h.retain(|_, g| g.as_array().is_none_or(|a| !a.is_empty()));
    }
    if v["hooks"].as_object().is_some_and(Map::is_empty) { v.as_object_mut().unwrap().shift_remove("hooks"); }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ev(a: &mut Agents, e: &str, more: Value) -> After { let mut v = json!({"hook_event_name": e, "session_id": "s1", "cwd": "D:\\Code\\kelp"}); for (k, x) in more.as_object().unwrap() { v[k] = x.clone(); } a.hook(Agent::Claude, &v, 7, 42, 1000) }
    #[test]
    fn follows_a_turn() {
        let mut a = Agents::default();
        ev(&mut a, "SessionStart", json!({})); assert!(a.working().is_none());
        ev(&mut a, "UserPromptSubmit", json!({"prompt": "fix the tests"})); assert_eq!(a.working().unwrap().summary, "fix the tests"); assert_eq!(a.list[0].folder, "kelp");
        assert_eq!(ev(&mut a, "PermissionRequest", json!({"tool_name": "Bash", "tool_input": {"command": "rm -rf build", "description": "Clear the build"}})), After::Asked);
        let w = a.waiting().unwrap().ask.clone().unwrap(); assert_eq!((w.title.as_str(), w.detail.as_str(), w.id), ("Clear the build", "rm -rf build", 42));
        assert_eq!(ev(&mut a, "Notification", json!({"notification_type": "permission_prompt", "message": "x"})), After::Nothing); assert!(a.waiting().unwrap().ask.is_some());
        a.answered(42, 1001); assert!(a.waiting().is_none());
        assert_eq!(ev(&mut a, "Stop", json!({"last_assistant_message": "All green."})), After::Finished); assert_eq!(ev(&mut a, "Stop", json!({})), After::Nothing);
        ev(&mut a, "SessionEnd", json!({})); assert!(a.list.is_empty());
    }
    #[test]
    fn clock_runs_through_a_whole_turn() {
        let mut a = Agents::default(); let mut at = |e: &str, now: i64| { a.hook(Agent::Claude, &json!({"hook_event_name": e, "session_id": "s1"}), 0, 1, now); a.list[0].since };
        assert_eq!(at("UserPromptSubmit", 1000), 1000); assert_eq!(at("PreToolUse", 5000), 1000); assert_eq!(at("PostToolUse", 9000), 1000); assert_eq!(at("PreToolUse", 9500), 1000);
        assert_eq!(at("Stop", 12_000), 12_000); assert_eq!(at("UserPromptSubmit", 20_000), 20_000); assert_eq!(at("UserPromptSubmit", 30_000), 30_000);
    }
    #[test]
    fn ignores_nonsense() { let mut a = Agents::default(); for v in [json!(null), json!([]), json!({"hook_event_name": 3}), json!({"hook_event_name": "Stop"})] { assert_eq!(a.hook(Agent::Codex, &v, 0, 0, 0), After::Nothing); } assert!(a.list.is_empty()); }
    #[test]
    fn late_notice_does_not_ask_again() { let mut a = Agents::default(); ev(&mut a, "PermissionRequest", json!({"tool_name": "Bash", "tool_input": {"command": "ls"}})); let id = a.waiting().unwrap().ask.as_ref().unwrap().id; a.answered(id, 0); assert_eq!(ev(&mut a, "Notification", json!({"notification_type": "permission_prompt", "message": "x"})), After::Nothing); assert!(a.waiting().is_none()); }
    #[test]
    fn idle_notice_is_not_a_question() { let mut a = Agents::default(); ev(&mut a, "SessionStart", json!({})); assert_eq!(ev(&mut a, "Notification", json!({"notification_type": "idle_prompt"})), After::Nothing); assert!(a.waiting().is_none()); }
    #[test]
    fn setup_keeps_what_was_there() {
        let before = "{\n  \"theme\": \"dark\",\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"say done\"\n          }\n        ]\n      }\n    ]\n  },\n  \"model\": \"opus\"\n}\n";
        for a in [Agent::Claude, Agent::Codex, Agent::Gemini] {
            let exe = "C:\\Users\\A B\\Kelp\\bin\\kelp.exe"; let on = connect(before, a, exe).unwrap();
            assert!(connected(&on, a) && !connected(before, a)); assert!(on.contains("say done"));
            assert_eq!(connect(&on, a, exe).unwrap(), on, "twice changes nothing"); assert_eq!(disconnect(&on, a).unwrap(), before, "undo restores it exactly");
        }
        assert_eq!(disconnect(&connect("", Agent::Claude, "kelp.exe").unwrap(), Agent::Claude).unwrap(), "{}\n");
        assert!(connect("{ // comment\n}", Agent::Claude, "kelp.exe").is_err()); assert!(connect("[]", Agent::Claude, "kelp.exe").is_err());
    }
    #[test]
    fn answers_parse() { let v: Value = serde_json::from_str(&answer(false)).unwrap(); assert_eq!(v["hookSpecificOutput"]["decision"]["behavior"], "deny"); }
}
