//! Widgets that people add themselves. A widget is one small JSON file that says what to draw; it cannot run code.
//! Its numbers and words may be little sums such as `max(0, 8 - glasses)`, which are read once and worked out for every picture.
//! widgets/FORMAT.md describes the format. site/src/widget.ts reads the same files for the web page, so the two have to agree.
use serde_json::{Map, Value};
use std::{collections::HashMap, sync::Arc};

pub const WIDE: f32 = 640.0;
pub const TALL: f32 = 168.0;
const MOST: usize = 64 * 1024;

// ---------------------------------------------------------------- values
#[derive(Clone, Debug, PartialEq)]
pub enum V { N(f64), S(Arc<str>), J(Arc<Value>) }
impl V {
    pub fn s(s: &str) -> V { V::S(s.into()) }
    pub fn from(v: &Value) -> V { match v { Value::Number(n) => V::N(n.as_f64().unwrap_or(0.0)), Value::String(s) => V::s(s), Value::Bool(b) => V::N(*b as u8 as f64), Value::Null => V::s(""), v => V::J(Arc::new(v.clone())) } }
    pub fn json(&self) -> Value { match self { V::N(n) => serde_json::Number::from_f64(*n).map_or(Value::Null, Value::Number), V::S(s) => Value::String(s.to_string()), V::J(j) => (**j).clone() } }
    pub fn num(&self) -> f64 { match self { V::N(n) if n.is_finite() => *n, V::S(s) => s.trim().parse().ok().filter(|n: &f64| n.is_finite()).unwrap_or(0.0), _ => 0.0 } }
    pub fn yes(&self) -> bool { match self { V::N(n) => *n != 0.0, V::S(s) => !s.is_empty(), V::J(_) => true } }
    pub fn text(&self) -> String { match self { V::N(n) => { let n = if n.is_finite() { (n * 1e6).round() / 1e6 } else { 0.0 }; if n == 0.0 { "0".into() } else { format!("{n}") } } V::S(s) => s.to_string(), V::J(_) => String::new() } }
    fn at(&self, k: &V) -> V { match self { V::J(j) => match (&**j, k) { (Value::Array(a), k) => a.get(k.num().max(0.0) as usize), (Value::Object(o), k) => o.get(&k.text()), _ => None }.map_or(V::s(""), V::from), _ => V::s("") } }
}

// ---------------------------------------------------------------- sums
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op { Or, And, Eq, Ne, Lt, Le, Gt, Ge, Add, Sub, Mul, Div, Mod }
#[derive(Clone, Debug, PartialEq)]
pub enum E { Is(V), Var(String), At(Box<E>, Box<E>), Not(Box<E>), Two(Op, Box<E>, Box<E>), Pick(Box<E>, Box<E>, Box<E>), Call(&'static str, Vec<E>) }
/// Every function, with how few and how many values it takes.
const CALLS: [(&str, usize, usize); 26] = [("min", 1, 9), ("max", 1, 9), ("abs", 1, 1), ("floor", 1, 1), ("ceil", 1, 1), ("round", 1, 1), ("sqrt", 1, 1), ("sin", 1, 1), ("cos", 1, 1), ("pow", 2, 2), ("mod", 2, 2), ("rand", 1, 1), ("num", 1, 1), ("len", 1, 1), ("pad", 2, 2), ("fixed", 2, 2), ("upper", 1, 1), ("lower", 1, 1), ("has", 2, 2), ("word", 2, 2), ("part", 3, 3), ("clock", 1, 1), ("days", 2, 2), ("put", 3, 3), ("cat", 0, 99), ("group", 1, 1)];
const OPS: [(&str, Op, u8); 13] = [("||", Op::Or, 1), ("&&", Op::And, 2), ("==", Op::Eq, 3), ("!=", Op::Ne, 3), ("<=", Op::Le, 4), (">=", Op::Ge, 4), ("<", Op::Lt, 4), (">", Op::Gt, 4), ("+", Op::Add, 5), ("-", Op::Sub, 5), ("*", Op::Mul, 6), ("/", Op::Div, 6), ("%", Op::Mod, 6)];

struct Reader<'a> { s: &'a str, i: usize, deep: u32 }
impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str { &self.s[self.i..] }
    fn skip(&mut self) { let r = self.rest(); self.i += r.len() - r.trim_start().len(); }
    fn eat(&mut self, t: &str) -> bool { self.skip(); let y = self.rest().starts_with(t); if y { self.i += t.len(); } y }
    fn need(&mut self, t: &str) -> Result<(), String> { if self.eat(t) { Ok(()) } else { Err(format!("`{}` needs a `{t}`", self.s)) } }
    fn name(&mut self) -> Option<&'a str> { self.skip(); let r = self.rest(); if !r.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') { return None; } let n = r.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(r.len()); self.i += n; Some(&r[..n]) }
    fn all(&mut self) -> Result<E, String> {
        self.deep += 1; if self.deep > 40 { return Err(format!("`{}` is nested too deeply", self.s)); }
        let a = self.sum(0)?; let r = if self.eat("?") { let b = self.all()?; self.need(":")?; E::Pick(Box::new(a), Box::new(b), Box::new(self.all()?)) } else { a }; self.deep -= 1; Ok(r)
    }
    fn sum(&mut self, least: u8) -> Result<E, String> {
        let mut a = self.one()?;
        loop { self.skip(); let Some((t, op, p)) = OPS.iter().find(|o| self.rest().starts_with(o.0)).copied().filter(|o| o.2 > least) else { return Ok(a) }; self.i += t.len(); let b = self.sum(p)?; a = E::Two(op, Box::new(a), Box::new(b)); }
    }
    fn one(&mut self) -> Result<E, String> {
        self.deep += 1; if self.deep > 40 { return Err(format!("`{}` is nested too deeply", self.s)); } self.skip(); let r = self.rest(); let c = r.chars().next().ok_or(format!("`{}` stops too early", self.s))?;
        let mut a = if self.eat("!") { E::Not(Box::new(self.one()?)) } else if self.eat("-") { E::Two(Op::Sub, Box::new(E::Is(V::N(0.0))), Box::new(self.one()?)) } else if self.eat("(") { let e = self.all()?; self.need(")")?; e }
        else if c == '\'' || c == '"' { let n = r[1..].find(c).ok_or(format!("`{}` has an open quote", self.s))?; self.i += n + 2; E::Is(V::s(&r[1..n + 1])) }
        else if c.is_ascii_digit() || c == '.' { let n = r.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(r.len()); self.i += n; E::Is(V::N(r[..n].parse().map_err(|_| format!("`{}` is not a number", &r[..n]))?)) }
        else if let Some(n) = self.name() {
            if self.eat("(") {
                let f = CALLS.iter().find(|f| f.0 == n && n != "cat").ok_or(format!("there is no function `{n}`"))?; let mut v = vec![]; if !self.eat(")") { loop { v.push(self.all()?); if self.eat(")") { break; } self.need(",")?; } }
                if v.len() < f.1 || v.len() > f.2 { return Err(format!("`{n}` takes {} values", if f.1 == f.2 { f.1.to_string() } else { format!("{} to {}", f.1, f.2) })); } E::Call(f.0, v)
            } else { E::Var(n.into()) }
        } else { return Err(format!("`{}` has a `{c}` that makes no sense there", self.s)) };
        loop { if self.eat("[") { let k = self.all()?; self.need("]")?; a = E::At(Box::new(a), Box::new(k)); } else if self.rest().starts_with('.') { self.i += 1; let k = self.name().ok_or(format!("`{}` has a lost dot", self.s))?; a = E::At(Box::new(a), Box::new(E::Is(V::s(k)))); } else { break; } }
        self.deep -= 1; Ok(a)
    }
}
pub fn sum(s: &str) -> Result<E, String> { let mut r = Reader { s, i: 0, deep: 0 }; let e = r.all()?; r.skip(); if r.rest().is_empty() { Ok(e) } else { Err(format!("`{s}` does not end where it should, at `{}`", r.rest())) } }
/// Words with sums in curly brackets: `{left} of 8 glasses`.
pub fn words(s: &str) -> Result<E, String> {
    let mut v = vec![]; let mut r = s; while let Some(a) = r.find('{') { if a > 0 { v.push(E::Is(V::s(&r[..a]))); } let n = r[a..].find('}').ok_or(format!("`{s}` has a bracket that stays open"))?; v.push(sum(&r[a + 1..a + n])?); r = &r[a + n + 1..]; }
    if !r.is_empty() { v.push(E::Is(V::s(r))); } Ok(if v.len() == 1 { v.remove(0) } else { E::Call("cat", v) })
}

/// The time, as widgets see it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Now { pub year: i32, pub month: u32, pub day: u32, pub weekday: u32, pub hour: u32, pub minute: u32, pub second: u32, /** Seconds since 1970. */ pub epoch: f64, /** Seconds that run smoothly, for movement. */ pub t: f64 }
const TIMES: [&str; 11] = ["year", "month", "day", "weekday", "hour", "minute", "second", "now", "today", "t", "i"];
pub struct Env<'a> { pub vars: &'a HashMap<String, V>, pub now: Now, pub i: f64 }
pub fn days_since(s: &str) -> Option<f64> { days(s) }
/// Days since 1970 for a date such as 2026-12-31.
fn days(s: &str) -> Option<f64> { let mut p = s.trim().get(..10)?.split('-'); let (y, m, d): (i64, i64, i64) = (p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?.parse().ok()?); if !(1..=12).contains(&m) || !(1..=31).contains(&d) { return None; } let y = if m <= 2 { y - 1 } else { y }; let era = y.div_euclid(400); let yoe = y - era * 400; let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1; Some((era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468) as f64) }
impl E {
    pub fn get(&self, e: &Env) -> V {
        match self {
            E::Is(v) => v.clone(), E::Not(a) => V::N(!a.get(e).yes() as u8 as f64), E::At(a, k) => a.get(e).at(&k.get(e)), E::Pick(a, b, c) => if a.get(e).yes() { b.get(e) } else { c.get(e) },
            E::Var(n) => { if let Some(v) = e.vars.get(n) { return v.clone(); } let w = &e.now; V::N(match n.as_str() { "i" => e.i, "t" => w.t, "now" => w.epoch, "year" => w.year as f64, "month" => w.month as f64, "day" => w.day as f64, "weekday" => w.weekday as f64, "hour" => w.hour as f64, "minute" => w.minute as f64, "second" => w.second as f64, "today" => return V::s(&format!("{:04}-{:02}-{:02}", w.year, w.month, w.day)), _ => return V::s("") }) }
            E::Two(op, a, b) => { let a = a.get(e); match op { Op::Or => return if a.yes() { a } else { b.get(e) }, Op::And => return if a.yes() { b.get(e) } else { a }, _ => {} } let b = b.get(e); let same = || match (&a, &b) { (V::S(x), V::S(y)) => x == y, (V::N(_), V::N(_)) => a.num() == b.num(), _ => a.text() == b.text() };
                let (x, y) = (a.num(), b.num()); let yes = |b: bool| b as u8 as f64; V::N(match op { Op::Add => return if matches!((&a, &b), (V::N(_), V::N(_))) { V::N(x + y) } else { V::s(&(a.text() + &b.text())) }, Op::Sub => x - y, Op::Mul => x * y, Op::Div => if y == 0.0 { 0.0 } else { x / y }, Op::Mod => if y == 0.0 { 0.0 } else { x % y }, Op::Eq => yes(same()), Op::Ne => yes(!same()), Op::Lt => yes(x < y), Op::Le => yes(x <= y), Op::Gt => yes(x > y), _ => yes(x >= y) }) }
            E::Call(f, v) => {
                if *f == "cat" { return V::s(&v.iter().map(|x| x.get(e).text()).collect::<String>()); } let v: Vec<V> = v.iter().map(|x| x.get(e)).collect(); let n = |i: usize| v[i].num(); let list = |i: usize| match &v[i] { V::J(j) => j.as_array().cloned().unwrap_or_default(), _ => vec![] };
                V::N(match *f {
                    "min" => v.iter().map(V::num).fold(f64::MAX, f64::min), "max" => v.iter().map(V::num).fold(f64::MIN, f64::max), "abs" => n(0).abs(), "floor" => n(0).floor(), "ceil" => n(0).ceil(), "round" => (n(0) + 0.5).floor(), "sqrt" => n(0).max(0.0).sqrt(), "sin" => n(0).sin(), "cos" => n(0).cos(), "pow" => { let p = n(0).powf(n(1)); if p.is_finite() { p } else { 0.0 } } "mod" => if n(1) == 0.0 { 0.0 } else { n(0) - n(1) * (n(0) / n(1)).floor() }, "num" => n(0),
                    // The same made-up number for the same seed, here and in a browser.
                    "rand" => { let x = (n(0) * 12.9898 + 4.1414).sin() * 43_758.547; x - x.floor() }
                    "len" => match &v[0] { V::J(j) => j.as_array().map_or_else(|| j.as_object().map_or(0, Map::len), Vec::len) as f64, x => x.text().chars().count() as f64 }, "has" => match &v[0] { V::J(_) => list(0).iter().any(|x| V::from(x).text() == v[1].text()) as u8 as f64, x => x.text().contains(&v[1].text()) as u8 as f64 }, "days" => match (days(&v[0].text()), days(&v[1].text())) { (Some(a), Some(b)) => b - a, _ => 0.0 },
                    "pad" => return V::s(&format!("{:0>1$}", v[0].text(), n(1).clamp(0.0, 20.0) as usize)), "fixed" => return V::s(&format!("{:.*}", n(1).clamp(0.0, 6.0) as usize, n(0))), "upper" => return V::s(&v[0].text().to_uppercase()), "lower" => return V::s(&v[0].text().to_lowercase()),
                    "word" => return V::s(v[0].text().split(',').nth(n(1).max(0.0) as usize).unwrap_or("").trim()), "part" => return V::s(&v[0].text().chars().skip(n(1).max(0.0) as usize).take(n(2).max(0.0) as usize).collect::<String>()), "clock" => return V::s(&crate::clock((n(0).max(0.0) * 1000.0) as i64)), "group" => return V::s(&group(&v[0].text())),
                    // A copy of the list with one place changed.
                    "put" => { let mut l = list(0); let at = n(1).max(0.0) as usize; if at < 366 { while l.len() <= at { l.push(Value::from(0)); } l[at] = v[2].json(); } return V::J(Arc::new(Value::Array(l))); }
                    _ => 0.0,
                })
            }
        }
    }
    fn each(&self, f: &mut impl FnMut(&str)) { match self { E::Is(_) => {} E::Var(n) => f(n), E::Not(a) => a.each(f), E::At(a, b) | E::Two(_, a, b) => { a.each(f); b.each(f); } E::Pick(a, b, c) => { a.each(f); b.each(f); c.each(f); } E::Call(_, v) => v.iter().for_each(|a| a.each(f)) } }
}
/// 12345.6 as 12,345.6
fn group(s: &str) -> String { let (a, b) = s.split_once('.').map_or((s, None), |x| (x.0, Some(x.1))); let (m, d) = a.strip_prefix('-').map_or(("", a), |d| ("-", d)); let n = d.len(); let mut o = String::from(m); for (i, c) in d.chars().enumerate() { if i > 0 && (n - i) % 3 == 0 { o.push(','); } o.push(c); } if let Some(b) = b { o.push('.'); o += b; } o }

// ---------------------------------------------------------------- the file
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Is { Text, Box, Dot, Ring, Bar, Line, Icon, Pebble, Pixels, Input }
const KINDS: [(&str, Is, &[&str]); 10] = [("text", Is::Text, &["x", "y", "text"]), ("box", Is::Box, &["x", "y", "w", "h"]), ("dot", Is::Dot, &["x", "y", "r"]), ("ring", Is::Ring, &["x", "y", "r", "value"]), ("bar", Is::Bar, &["x", "y", "w", "value"]), ("line", Is::Line, &["x", "y", "x2", "y2"]), ("icon", Is::Icon, &["x", "y", "icon"]), ("pebble", Is::Pebble, &["x", "y"]), ("pixels", Is::Pixels, &["x", "y", "rows"]), ("input", Is::Input, &["x", "y", "w", "keep"])];
const NUMS: [&str; 15] = ["x", "y", "w", "h", "r", "x2", "y2", "size", "round", "thick", "value", "fade", "when", "each", "cell"];
const TEXTS: [&str; 10] = ["text", "colour", "back", "icon", "move", "font", "align", "say", "hint", "keep"];
const COLOURS: [&str; 10] = ["foam", "mist", "gold", "orange", "mint", "coral", "dark", "slate", "line", "clear"];
pub const MOVES: [&str; 9] = ["idle", "wave", "sleep", "dance", "groove", "work", "float", "swim", "phones"];

/// What a click does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tap { pub set: Vec<(String, E)>, pub open: Option<E>, pub copy: Option<E>, pub timer: Option<E> }
#[derive(Clone, Debug)]
pub struct El { pub is: Is, p: Vec<(&'static str, E)>, pub tap: Option<Tap>, /** Pixel art: one letter for each cell. */ pub rows: Vec<String>, pub dyes: Vec<(char, E)> }
impl El {
    fn find(&self, k: &str) -> Option<&E> { self.p.iter().find(|p| p.0 == k).map(|p| &p.1) }
    pub fn num(&self, k: &str, e: &Env, or: f32) -> f32 { self.find(k).map_or(or, |x| x.get(e).num().clamp(-1e5, 1e5) as f32) }
    pub fn text(&self, k: &str, e: &Env, or: &str) -> String { self.find(k).map_or(or.into(), |x| x.get(e).text()) }
    pub fn shown(&self, e: &Env) -> bool { self.find("when").is_none_or(|x| x.get(e).yes()) }
    pub fn times(&self, e: &Env) -> usize { self.find("each").map_or(1, |x| x.get(e).num().clamp(0.0, 200.0) as usize) }
}
#[derive(Clone, Debug)]
pub struct Fetch { pub name: String, pub url: E, pub host: String, /** Seconds between two questions. */ pub every: f64 }
#[derive(Clone, Debug)]
pub struct Widget { pub id: String, pub name: String, pub about: String, pub by: String, pub kind: String, pub icon: String, pub keep: HashMap<String, V>, pub fetch: Vec<Fetch>, pub sample: HashMap<String, V>, lets: Vec<(String, E)>, pub show: Vec<El>, /** Draws with `t`, so it moves all the time. */ pub moves: bool, /** Shows seconds. */ pub ticks: bool, /** The file itself. */ pub source: String }

impl Fetch {
    /// The address with the answers filled in, made safe. Nothing is asked while one of them is empty.
    pub fn address(&self, e: &Env) -> Option<String> {
        let safe = |s: String| s.trim().bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~,".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>(); let parts = match &self.url { E::Call("cat", v) => v.as_slice(), one => std::slice::from_ref(one) };
        let mut s = String::new(); for p in parts { if let E::Is(v) = p { s += &v.text(); } else { let t = safe(p.get(e).text()); if t.is_empty() || t.chars().all(|c| c == '.') { return None; } s += &t; } } Some(s)
    }
}
impl Widget {
    /// Reads a widget, or says in plain words what is wrong with it.
    pub fn parse(s: &str) -> Result<Widget, String> {
        if s.len() > MOST { return Err("The file is larger than 64 KB.".into()); } let v: Value = serde_json::from_str(s).map_err(|e| format!("This is not valid JSON: {e}"))?; Widget::read(&v)
    }
    pub fn read(v: &Value) -> Result<Widget, String> {
        let o = v.as_object().ok_or("A widget is a JSON object.")?; if o.get("kelp").and_then(Value::as_u64) != Some(1) { return Err("It has to say \"kelp\": 1.".into()); }
        for k in o.keys() { if !["kelp", "id", "name", "about", "by", "kind", "icon", "keep", "fetch", "sample", "let", "show"].contains(&k.as_str()) { return Err(format!("There is no `{k}` in a widget.")); } }
        let text = |k: &str, most: usize| o.get(k).and_then(Value::as_str).map(|s| crate::short(s, most)).unwrap_or_default(); let name = text("name", 28); if name.is_empty() { return Err("It needs a `name`.".into()); }
        let id: String = { let s = text("id", 40); if s.is_empty() { name.clone() } else { s } }.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>().trim_matches('-').to_string(); if id.is_empty() { return Err("The `id` needs letters or numbers.".into()); }
        let map = |k: &str| -> Result<Map<String, Value>, String> { match o.get(k) { None => Ok(Map::new()), Some(Value::Object(m)) => Ok(m.clone()), _ => Err(format!("`{k}` has to be an object.")) } }; let named = |k: &str| { let ok = k.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !TIMES.contains(&k); if ok { Ok(()) } else { Err(format!("`{k}` cannot be used as a name.")) } };
        let keep: HashMap<String, V> = map("keep")?.iter().map(|(k, v)| named(k).map(|_| (k.clone(), V::from(v)))).collect::<Result<_, _>>()?; let sample = map("sample")?.iter().map(|(k, v)| (k.clone(), V::from(v))).collect();
        let mut fetch = vec![]; for (k, f) in &map("fetch")? {
            named(k)?; let url = f["url"].as_str().ok_or(format!("`{k}` needs a `url`."))?; let rest = url.strip_prefix("https://").ok_or(format!("`{k}` has to use https."))?; let host = rest.split(['/', '?', '#']).next().unwrap_or(""); if host.is_empty() || host.contains(['{', '@', ':']) || !host.rsplit('.').next().is_some_and(|t| t.len() > 1 && t.len() < host.len() && t.chars().all(|c| c.is_ascii_alphabetic())) { return Err(format!("`{k}` needs a plain web address.")); }
            fetch.push(Fetch { name: k.clone(), url: words(url)?, host: host.to_lowercase(), every: f["every"].as_f64().unwrap_or(900.0).clamp(60.0, 86_400.0) }); } if fetch.len() > 4 { return Err("A widget can ask at most 4 addresses.".into()); }
        let mut lets = vec![]; match o.get("let") { None => {} Some(Value::Array(a)) => for p in a { let (Some(k), Some(x)) = (p[0].as_str(), p.get(1)) else { return Err("`let` is a list of pairs, such as [\"left\", \"8 - glasses\"].".into()) }; named(k)?; lets.push((k.to_string(), number(x).map_err(|e| format!("{k}: {e}"))?)); }, _ => return Err("`let` is a list of pairs, such as [\"left\", \"8 - glasses\"].".into()) }
        let list = o.get("show").and_then(Value::as_array).ok_or("It needs a `show` list.")?; if list.is_empty() || list.len() > 200 { return Err("`show` needs 1 to 200 things.".into()); }
        let show = list.iter().enumerate().map(|(i, e)| element(e).map_err(|m| format!("Thing {} in `show`: {m}", i + 1))).collect::<Result<Vec<_>, _>>()?;
        let mut w = Widget { id, name, about: text("about", 120), by: text("by", 40), kind: text("kind", 20), icon: { let i = text("icon", 30); if i.is_empty() { "star".into() } else { i } }, keep, fetch, sample, lets, show, moves: false, ticks: false, source: serde_json::to_string_pretty(v).unwrap_or_default() }; w.check()?; Ok(w)
    }
    /// Every name in it has to mean something.
    fn check(&mut self) -> Result<(), String> {
        let mut seen = vec![]; let mut see = |e: &E| e.each(&mut |n| if !seen.iter().any(|s| s == n) { seen.push(n.to_string()) });
        for f in &self.fetch { see(&f.url); } for l in &self.lets { see(&l.1); } for s in &self.show { for p in &s.p { see(&p.1); } for d in &s.dyes { see(&d.1); } if let Some(t) = &s.tap { for x in &t.set { see(&x.1); } for x in [&t.open, &t.copy, &t.timer].into_iter().flatten() { see(x); } } }
        for s in &self.show { let to = s.tap.iter().flat_map(|t| t.set.iter().map(|x| x.0.clone())).chain(s.find("keep").map(|k| if let E::Is(v) = k { v.text() } else { String::new() })); for k in to { if !self.keep.contains_key(&k) { return Err(format!("`{k}` has to be in `keep` before it can change.")); } } }
        for n in &seen { if !TIMES.contains(&n.as_str()) && !self.keep.contains_key(n) && !self.lets.iter().any(|l| &l.0 == n) && !self.fetch.iter().any(|f| &f.name == n) { return Err(format!("Nothing is called `{n}`.")); } }
        let has = |n: &str| seen.iter().any(|s| s == n); (self.moves, self.ticks) = (has("t"), has("second") || has("now")); Ok(())
    }
    /// All the names and what they stand for right now.
    pub fn vars(&self, kept: &HashMap<String, V>, got: &HashMap<String, V>, now: Now) -> HashMap<String, V> {
        let mut vars = self.keep.clone(); for (k, v) in kept { if vars.contains_key(k) { vars.insert(k.clone(), v.clone()); } } for f in &self.fetch { vars.insert(f.name.clone(), got.get(&f.name).cloned().unwrap_or(V::s(""))); }
        for (k, e) in &self.lets { let v = e.get(&Env { vars: &vars, now, i: 0.0 }); vars.insert(k.clone(), v); } vars
    }
    pub fn hosts(&self) -> Vec<String> { let mut h: Vec<String> = self.fetch.iter().map(|f| f.host.clone()).collect(); h.sort(); h.dedup(); h }
}
fn number(v: &Value) -> Result<E, String> { match v { Value::Number(_) | Value::Bool(_) => Ok(E::Is(V::from(v))), Value::String(s) => sum(s), _ => Err("a number or a sum is missing".into()) } }
fn wording(v: &Value) -> Result<E, String> { match v { Value::String(s) => words(s), Value::Number(_) => Ok(E::Is(V::from(v))), _ => Err("some text is missing".into()) } }
/// A colour that is written out has to be one that exists.
fn tint(v: &Value) -> Result<E, String> { if let Value::String(s) = v { if !s.contains('{') && !COLOURS.contains(&s.trim()) && !(s.len() == 7 && s.starts_with('#') && u32::from_str_radix(&s[1..], 16).is_ok()) { return Err(format!("there is no colour `{s}`. Use {} or one like #7FD6A8", COLOURS.join(", "))); } } wording(v) }
fn element(v: &Value) -> Result<El, String> {
    let o = v.as_object().ok_or("it has to be an object")?; let kind = o.get("is").and_then(Value::as_str).unwrap_or(""); let (_, is, need) = *KINDS.iter().find(|k| k.0 == kind).ok_or(format!("`is` has to be one of {}", KINDS.map(|k| k.0).join(", ")))?;
    for k in need { if !o.contains_key(*k) { return Err(format!("a {kind} needs `{k}`")); } } let mut e = El { is, p: vec![], tap: None, rows: vec![], dyes: vec![] };
    for (k, v) in o {
        if k == "is" { continue; } if let Some(n) = NUMS.iter().find(|n| *n == k) { e.p.push((n, number(v).map_err(|m| format!("{k}: {m}"))?)); } else if let Some(n) = TEXTS.iter().find(|n| *n == k) { e.p.push((n, if k == "keep" { E::Is(V::from(v)) } else if k == "colour" || k == "back" { tint(v).map_err(|m| format!("{k}: {m}"))? } else { wording(v).map_err(|m| format!("{k}: {m}"))? })); }
        else if k == "rows" { e.rows = v.as_array().ok_or("`rows` is a list of words")?.iter().map(|r| r.as_str().unwrap_or("").chars().take(64).collect()).take(40).collect(); } else if k == "dyes" { for (c, d) in v.as_object().ok_or("`dyes` is an object")? { if let Some(c) = c.chars().next() { e.dyes.push((c, tint(d)?)); } } }
        else if k == "tap" {
            let t = v.as_object().ok_or("`tap` is an object")?; let mut tap = Tap::default(); for (k, v) in t { match k.as_str() { "set" => for (n, v) in v.as_object().ok_or("`set` is an object")? { tap.set.push((n.clone(), number(v).map_err(|m| format!("{n}: {m}"))?)); }, "open" => { if !v.as_str().is_some_and(|u| u.starts_with("https://")) { return Err("`open` has to start with https://".into()); } tap.open = Some(wording(v)?) } "copy" => tap.copy = Some(wording(v)?), "timer" => tap.timer = Some(wording(v)?), _ => return Err(format!("a tap cannot `{k}`")) } } e.tap = Some(tap);
        } else { return Err(format!("a {kind} has no `{k}`")); }
    } Ok(e)
}
/// The first widget in an answer that may have words or a code block around it.
pub fn find(answer: &str) -> Result<Widget, String> { let a = answer.find('{').ok_or("There is no widget in the answer.")?; let mut it = serde_json::Deserializer::from_str(&answer[a..]).into_iter::<Value>(); match it.next() { Some(Ok(v)) => Widget::read(&v), Some(Err(e)) => Err(format!("This is not valid JSON: {e}")), None => Err("There is no widget in the answer.".into()) } }

#[cfg(test)]
mod tests {
    use super::*;
    fn calc(s: &str) -> String { let vars = HashMap::from([("n".to_string(), V::N(3.0)), ("w".into(), V::s("tea,milk , sugar")), ("d".into(), V::from(&serde_json::json!({"a": [1, {"b": "deep"}], "EUR": 0.5})))]); sum(s).unwrap().get(&Env { vars: &vars, now: Now { year: 2026, month: 12, day: 17, hour: 9, minute: 5, ..Default::default() }, i: 2.0 }).text() }
    #[test]
    fn sums() {
        let all: Vec<(String, String)> = serde_json::from_str(include_str!("../../../widgets/sums.json")).unwrap(); assert!(all.len() > 40); for (s, r) in all { assert_eq!(calc(&s), r, "{s}"); }
        for s in ["1 +", "(1", "what(1)", "'open", "1 2", "min()", "$", &"(".repeat(90)] { assert!(sum(s).is_err(), "{s}"); }
    }
    #[test]
    fn reads_and_refuses() {
        let good = r#"{"kelp":1,"name":"Glass of Water","keep":{"n":0},"let":[["left","8 - n"]],"show":[{"is":"text","x":10,"y":20,"text":"{left} to go"},{"is":"dot","x":"20 + i * 10","y":9,"r":4,"each":8,"tap":{"set":{"n":"i + 1"}}}]}"#;
        let w = Widget::parse(good).unwrap(); assert_eq!((w.id.as_str(), w.moves, w.show.len()), ("glass-of-water", false, 2)); let v = w.vars(&HashMap::from([("n".into(), V::N(3.0)), ("other".into(), V::N(1.0))]), &HashMap::new(), Now::default()); assert_eq!(w.show[0].text("text", &Env { vars: &v, now: Now::default(), i: 0.0 }, ""), "5 to go"); assert!(!v.contains_key("other"));
        let f = Widget::parse(r#"{"kelp":1,"name":"A","keep":{"q":"a/b c"},"fetch":{"g":{"url":"https://x.org/find/{q}?n=1"}},"show":[{"is":"dot","x":1,"y":1,"r":1}]}"#).unwrap(); let mut v = f.keep.clone(); assert_eq!(f.fetch[0].address(&Env { vars: &v, now: Now::default(), i: 0.0 }).unwrap(), "https://x.org/find/a%2Fb%20c?n=1"); v.insert("q".into(), V::s("..")); assert!(f.fetch[0].address(&Env { vars: &v, now: Now::default(), i: 0.0 }).is_none());
        assert_eq!(find(&format!("Here you go:\n```json\n{good}\n```\nEnjoy {{it}}")).unwrap().name, "Glass of Water");
        for (bad, why) in [("{}", "kelp"), (r#"{"kelp":1,"name":"A","show":[{"is":"script"}]}"#, "`is`"), (r#"{"kelp":1,"name":"A","show":[{"is":"dot","x":"who","y":1,"r":1}]}"#, "who"), (r#"{"kelp":1,"name":"A","fetch":{"a":{"url":"http://a.b"}},"show":[{"is":"dot","x":1,"y":1,"r":1}]}"#, "https"), (r#"{"kelp":1,"name":"A","fetch":{"a":{"url":"https://{x}.com/"}},"show":[{"is":"dot","x":1,"y":1,"r":1}]}"#, "address"), (r#"{"kelp":1,"name":"A","show":[{"is":"dot","x":1,"y":1,"r":1,"tap":{"open":"file:///c:/"}}]}"#, "https"), (r#"{"kelp":1,"name":"A","show":[{"is":"dot","x":1,"y":1,"r":1,"tap":{"set":{"q":"1"}}}]}"#, "keep"), (r#"{"kelp":1,"name":"A","show":[{"is":"dot","x":1,"y":1}]}"#, "`r`")] { let e = Widget::parse(bad).unwrap_err(); assert!(e.contains(why), "{e}"); }
    }
    /// Everything in the library has to work in the app.
    #[test]
    fn the_library_is_sound() {
        let all: Vec<Value> = serde_json::from_str(include_str!("../../../widgets/index.json")).unwrap(); assert!(all.len() >= 8); let mut ids = vec![];
        for v in &all { let w = Widget::read(v).unwrap_or_else(|e| panic!("{}: {e}", v["name"])); assert!(!w.about.is_empty() && !w.by.is_empty() && !w.kind.is_empty(), "{}", w.id); assert!(w.fetch.iter().all(|f| w.sample.contains_key(&f.name)), "{} needs a sample", w.id); let now = Now { year: 2026, month: 12, day: 17, epoch: 1.8e9, ..Default::default() }; let vars = w.vars(&HashMap::new(), &w.sample, now); for s in &w.show { for i in 0..s.times(&Env { vars: &vars, now, i: 0.0 }) { let e = Env { vars: &vars, now, i: i as f64 }; if !s.shown(&e) { continue; } let (x, y) = (s.num("x", &e, 0.0), s.num("y", &e, 0.0)); assert!((-4.0..=WIDE + 4.0).contains(&x) && (-4.0..=TALL + 4.0).contains(&y), "{} draws outside at {x}, {y}", w.id); } } ids.push(w.id); }
        ids.sort(); let n = ids.len(); ids.dedup(); assert_eq!(n, ids.len());
    }
}
