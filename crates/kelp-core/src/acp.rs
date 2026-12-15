//! The Agent Client Protocol, version 1, seen from the client. Pure: lines in, lines out, so it can be tested without an agent.
//! https://agentclientprotocol.com
use crate::agents::{Ask, Choice};
use serde_json::{json, Value};
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum Happened { Ready, Text, Tool(String), Asked(Ask), Finished, Failed(String), NeedsSignIn }
#[derive(Clone, Copy, PartialEq)]
enum Step { Hello, Session, Prompt }

pub struct Client { next: i64, session: Option<String>, folder: String, first: Option<String>, wait: HashMap<i64, Step>, asks: Vec<(u64, Value)>, tools: HashMap<String, (String, String)>, /** What the agent said in this turn. */ pub text: String, pub busy: bool }

impl Client {
    /// Starts a session in `folder` and sends `task` as soon as the agent is ready.
    pub fn new(folder: &str, task: &str) -> (Client, Vec<Value>) {
        let mut c = Client { next: 0, session: None, folder: folder.into(), first: Some(task.into()), wait: HashMap::new(), asks: vec![], tools: HashMap::new(), text: String::new(), busy: true };
        // Kelp offers no file or terminal access: the agent uses its own tools and its own rules.
        let hello = c.call(Step::Hello, "initialize", json!({"protocolVersion": 1, "clientCapabilities": {"fs": {"readTextFile": false, "writeTextFile": false}, "terminal": false}, "clientInfo": {"name": "kelp", "title": "Kelp", "version": env!("CARGO_PKG_VERSION")}}));
        (c, vec![hello])
    }
    fn call(&mut self, s: Step, method: &str, params: Value) -> Value { self.next += 1; self.wait.insert(self.next, s); json!({"jsonrpc": "2.0", "id": self.next, "method": method, "params": params}) }
    pub fn prompt(&mut self, text: &str) -> Vec<Value> {
        let Some(s) = self.session.clone() else { self.first = Some(text.into()); return vec![] };
        self.text.clear(); self.busy = true; vec![self.call(Step::Prompt, "session/prompt", json!({"sessionId": s, "prompt": [{"type": "text", "text": text}]}))]
    }
    /// None means the person walked away, which is never a yes.
    pub fn answer(&mut self, ask: u64, choice: Option<&str>) -> Vec<Value> {
        let Some(i) = self.asks.iter().position(|a| a.0 == ask) else { return vec![] }; let id = self.asks.remove(i).1;
        vec![json!({"jsonrpc": "2.0", "id": id, "result": {"outcome": match choice { Some(c) => json!({"outcome": "selected", "optionId": c}), None => json!({"outcome": "cancelled"}) }}})]
    }
    pub fn cancel(&mut self) -> Vec<Value> {
        let asks: Vec<u64> = self.asks.iter().map(|a| a.0).collect(); let mut out: Vec<Value> = vec![];
        if let Some(s) = &self.session { out.push(json!({"jsonrpc": "2.0", "method": "session/cancel", "params": {"sessionId": s}})); }
        for a in asks { out.extend(self.answer(a, None)); } out
    }
    /// Reads one message from the agent. `ask` numbers a permission request, if this is one.
    pub fn read(&mut self, v: &Value, ask: u64) -> (Vec<Value>, Vec<Happened>) {
        let method = v["method"].as_str();
        match (method, v.get("id")) {
            (Some("session/update"), _) => (vec![], self.update(&v["params"]["update"])),
            (Some("session/request_permission"), Some(id)) => {
                let p = &v["params"]; let call = &p["toolCall"]; self.learn(call); let known = self.tools.get(call["toolCallId"].as_str().unwrap_or("")).cloned().unwrap_or_default();
                let choices: Vec<Choice> = p["options"].as_array().into_iter().flatten().filter_map(|o| Some(Choice { id: o["optionId"].as_str()?.into(), label: o["name"].as_str()?.into(), yes: o["kind"].as_str().is_some_and(|k| k.starts_with("allow")) })).collect();
                self.asks.push((ask, id.clone())); let title = if known.0.is_empty() { "Allow this step?".into() } else { known.0 };
                (vec![], vec![Happened::Asked(Ask { id: ask, title, detail: known.1, choices })])
            }
            (Some(m), Some(id)) => (vec![json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": format!("Kelp does not support {m}")}})], vec![]),
            (None, Some(id)) => {
                let Some(step) = id.as_i64().and_then(|i| self.wait.remove(&i)) else { return (vec![], vec![]) };
                if let Some(e) = v.get("error") {
                    self.busy = false; let msg = e["message"].as_str().unwrap_or("The agent stopped.").to_string();
                    let sign = e["code"].as_i64() == Some(-32000) || msg.to_lowercase().contains("auth"); return (vec![], vec![if sign { Happened::NeedsSignIn } else { Happened::Failed(crate::short(&msg, 160)) }]);
                }
                match step {
                    Step::Hello => { let f = self.folder.clone(); (vec![self.call(Step::Session, "session/new", json!({"cwd": f, "mcpServers": []}))], vec![]) }
                    Step::Session => { self.session = v["result"]["sessionId"].as_str().map(String::from); if self.session.is_none() { return (vec![], vec![Happened::Failed("The agent did not start a session.".into())]); } let t = self.first.take().unwrap_or_default(); (self.prompt(&t), vec![Happened::Ready]) }
                    Step::Prompt => { self.busy = false; let r = v["result"]["stopReason"].as_str().unwrap_or(""); (vec![], vec![if r == "refusal" { Happened::Failed("The agent declined this task.".into()) } else { Happened::Finished }]) }
                }
            }
            _ => (vec![], vec![]),
        }
    }
    fn learn(&mut self, c: &Value) {
        let Some(id) = c["toolCallId"].as_str() else { return }; let e = self.tools.entry(id.into()).or_default(); if let Some(t) = c["title"].as_str() { e.0 = t.trim_matches('`').into(); }
        let input = &c["rawInput"]; let cmd = match &input["command"] { Value::String(s) => s.clone(), Value::Array(a) => a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" "), _ => String::new() };
        if !cmd.is_empty() { e.1 = cmd; } else if let Some(p) = c["locations"][0]["path"].as_str() { e.1 = p.into(); } else if let Some(p) = c["content"][0]["path"].as_str() { e.1 = p.into(); } else if input.as_object().is_some_and(|o| !o.is_empty()) { e.1 = input.to_string(); }
    }
    fn update(&mut self, u: &Value) -> Vec<Happened> {
        match u["sessionUpdate"].as_str() {
            Some("agent_message_chunk") => { self.text.push_str(u["content"]["text"].as_str().unwrap_or("")); if self.text.len() > 60_000 { let cut = (self.text.len() - 40_000..).find(|i| self.text.is_char_boundary(*i)).unwrap(); self.text.drain(..cut); } vec![Happened::Text] }
            Some("tool_call" | "tool_call_update") => { self.learn(u); if u["sessionUpdate"] == "tool_call" && !self.text.is_empty() && !self.text.ends_with("\n\n") { self.text.push_str("\n\n"); } match u["title"].as_str() { Some(t) => vec![Happened::Tool(crate::short(t.trim_matches('`'), 120))], None => vec![] } }
            Some("agent_thought_chunk") => vec![Happened::Tool("Thinking".into())],
            _ => vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn started() -> Client {
        let (mut c, o) = Client::new("C:\\work", "fix it"); assert_eq!(o[0]["method"], "initialize");
        let (o, _) = c.read(&json!({"jsonrpc": "2.0", "id": 1, "result": {"protocolVersion": 1}}), 0); assert_eq!(o[0]["params"]["cwd"], "C:\\work");
        let (o, h) = c.read(&json!({"id": 2, "result": {"sessionId": "s"}}), 0); assert_eq!(h, [Happened::Ready]); assert_eq!(o[0]["params"]["prompt"][0]["text"], "fix it"); c
    }
    #[test]
    fn whole_turn() {
        let mut c = started();
        c.read(&json!({"method": "session/update", "params": {"update": {"sessionUpdate": "tool_call", "toolCallId": "t", "title": "`npm test`", "rawInput": {"command": "npm test"}}}}), 0);
        let (_, h) = c.read(&json!({"id": 9, "method": "session/request_permission", "params": {"toolCall": {"toolCallId": "t"}, "options": [{"optionId": "a", "name": "Allow once", "kind": "allow_once"}, {"optionId": "r", "name": "Reject", "kind": "reject_once"}]}}), 77);
        let Happened::Asked(a) = &h[0] else { panic!() }; assert_eq!((a.title.as_str(), a.detail.as_str(), a.choices[0].yes, a.choices[1].yes), ("npm test", "npm test", true, false));
        let o = c.answer(77, Some("a")); assert_eq!(o[0], json!({"jsonrpc": "2.0", "id": 9, "result": {"outcome": {"outcome": "selected", "optionId": "a"}}})); assert!(c.answer(77, Some("a")).is_empty(), "answers once");
        c.read(&json!({"method": "session/update", "params": {"update": {"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": "All green."}}}}), 0); assert_eq!(c.text, "All green.");
        assert_eq!(c.read(&json!({"id": 3, "result": {"stopReason": "end_turn"}}), 0).1, [Happened::Finished]); assert!(!c.busy);
    }
    #[test]
    fn stopping_is_never_a_yes() { let mut c = started(); c.read(&json!({"id": "x", "method": "session/request_permission", "params": {"toolCall": {}, "options": []}}), 5); let o = c.cancel(); assert_eq!(o[0]["method"], "session/cancel"); assert_eq!(o[1]["result"]["outcome"]["outcome"], "cancelled"); }
    #[test]
    fn refuses_what_it_cannot_do_and_reports_sign_in() {
        let mut c = started(); assert_eq!(c.read(&json!({"id": 4, "method": "fs/read_text_file", "params": {}}), 0).0[0]["error"]["code"], -32601);
        assert_eq!(c.read(&json!({"id": 3, "error": {"code": -32000, "message": "Authentication required"}}), 0).1, [Happened::NeedsSignIn]); assert!(c.read(&json!({"id": 999, "result": {}}), 0).1.is_empty()); assert!(c.read(&json!([1, 2]), 0).1.is_empty());
    }
}
