//! The Pouch: files and copies in one list.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Text, Code, Link, Colour, Image, Files }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    pub id: u64,
    pub kind: Kind,
    pub text: String,
    pub files: Vec<String>,
    /// File name of the saved picture, inside Kelp's own folder.
    pub image: Option<String>,
    pub size: (u32, u32),
    pub at: i64,
    pub pinned: bool,
}
impl Default for Item { fn default() -> Self { Item { id: 0, kind: Kind::Text, text: String::new(), files: vec![], image: None, size: (0, 0), at: 0, pinned: false } } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter { All, Files, Text, Code, Colours }
pub const FILTERS: [(Filter, &str); 5] = [(Filter::All, "All"), (Filter::Files, "Files"), (Filter::Text, "Text"), (Filter::Code, "Code"), (Filter::Colours, "Colours")];

impl Item {
    pub fn name(&self) -> String {
        match self.kind {
            Kind::Files => {
                let first = self.files.first().map(|f| f.rsplit(['\\', '/']).find(|p| !p.is_empty()).unwrap_or(f).to_string()).unwrap_or_default();
                if self.files.len() > 1 { format!("{first} +{}", self.files.len() - 1) } else { first }
            }
            Kind::Image => "Picture".into(),
            Kind::Link => crate::short(self.text.trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www."), 60),
            _ => crate::short(&self.text, 60),
        }
    }
    pub fn fits(&self, f: Filter) -> bool {
        match f {
            Filter::All => true,
            Filter::Files => matches!(self.kind, Kind::Files | Kind::Image),
            Filter::Text => matches!(self.kind, Kind::Text | Kind::Link),
            Filter::Code => self.kind == Kind::Code,
            Filter::Colours => self.kind == Kind::Colour,
        }
    }
}

pub const MOST: usize = 200;
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pouch { pub items: Vec<Item>, next: u64 }
impl Pouch {
    /// Adds to the front. The same thing again moves up instead of repeating.
    pub fn add(&mut self, mut item: Item) -> u64 {
        if let Some(i) = self.items.iter().position(|o| o.kind == item.kind && o.text == item.text && o.files == item.files && o.image == item.image) {
            let mut old = self.items.remove(i); old.at = item.at; let id = old.id; self.items.insert(0, old); return id;
        }
        self.next += 1; item.id = self.next; self.items.insert(0, item);
        let mut loose = 0; self.items.retain(|i| i.pinned || { loose += 1; loose <= MOST });
        self.next
    }
    pub fn expire(&mut self, now: i64, days: u32) -> bool {
        let n = self.items.len();
        if days > 0 { self.items.retain(|i| i.pinned || now - i.at < days as i64 * 86_400_000); }
        n != self.items.len()
    }
    pub fn remove(&mut self, id: u64) -> Option<Item> { self.items.iter().position(|i| i.id == id).map(|i| self.items.remove(i)) }
    pub fn get(&self, id: u64) -> Option<&Item> { self.items.iter().find(|i| i.id == id) }
    pub fn pin(&mut self, id: u64) { if let Some(i) = self.items.iter_mut().find(|i| i.id == id) { i.pinned = !i.pinned; } }
    pub fn clear(&mut self) { self.items.retain(|i| i.pinned); }
    /// Pinned first, then newest first.
    pub fn view(&self, f: Filter, find: &str) -> Vec<&Item> {
        let q = find.trim().to_lowercase();
        let mut v: Vec<&Item> = self.items.iter().filter(|i| i.fits(f) && (q.is_empty() || i.text.to_lowercase().contains(&q) || i.files.iter().any(|p| p.to_lowercase().contains(&q)))).collect();
        v.sort_by_key(|i| !i.pinned); v
    }
}

/// `#rgb`, `#rrggbb` or `rgb(1, 2, 3)`.
pub fn colour(s: &str) -> Option<[u8; 3]> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix('#') {
        if !h.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
        let d = |a: usize, b: usize| u8::from_str_radix(&h[a..b], 16).ok();
        return match h.len() { 3 => Some([d(0, 1)? * 17, d(1, 2)? * 17, d(2, 3)? * 17]), 6 | 8 => Some([d(0, 2)?, d(2, 4)?, d(4, 6)?]), _ => None };
    }
    let body = s.strip_prefix("rgb(")?.strip_suffix(')')?;
    let mut v = body.split(',').map(|p| p.trim().parse::<u8>());
    let c = [v.next()?.ok()?, v.next()?.ok()?, v.next()?.ok()?];
    v.next().is_none().then_some(c)
}

pub fn classify(s: &str) -> Kind {
    let t = s.trim();
    if colour(t).is_some() { return Kind::Colour; }
    if !t.contains(char::is_whitespace) && (t.starts_with("http://") || t.starts_with("https://")) && t.len() > 10 { return Kind::Link; }
    let n = ["{", "};", "();", "=>", "->", "</", "::", " == ", " = ", "fn ", "def ", "const ", "let ", "import ", "#include", "return ", "SELECT ", "&&", "||"].iter().filter(|m| t.contains(**m)).count();
    let lines = t.lines().count();
    let ends = t.lines().filter(|l| l.trim_end().ends_with([';', '{', '}'])).count();
    let command = ["git ", "npm ", "npx ", "cargo ", "pip ", "cd ", "docker ", "sudo ", "curl ", "python ", "node ", "winget ", "$ "].iter().any(|p| t.starts_with(p)) && !t.ends_with('.') && lines < 4;
    if command || n >= 3 || (n >= 1 && ends > 0 && ends * 2 >= lines) { Kind::Code } else { Kind::Text }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn text(s: &str, at: i64) -> Item { Item { kind: classify(s), text: s.into(), at, ..Default::default() } }
    #[test]
    fn sorts_copies() {
        for (s, k) in [("#FF5A1F", Kind::Colour), ("rgb(1, 2, 3)", Kind::Colour), ("https://example.com/a?b=1", Kind::Link), ("cargo build --release", Kind::Code), ("let x = 4;\nprintln!(\"{x}\");", Kind::Code), ("Buy milk, eggs and bread.", Kind::Text), ("#hashtag", Kind::Text), ("see https://example.com now", Kind::Text), ("I let it go (really)", Kind::Text)] { assert_eq!(classify(s), k, "{s}"); }
        assert_eq!(colour("#abc"), Some([170, 187, 204])); assert_eq!(colour("#12345é"), None); assert_eq!(colour("rgb(1,2,300)"), None);
    }
    #[test]
    fn repeats_move_up_and_pins_stay() {
        let mut p = Pouch::default(); let a = p.add(text("a", 1)); p.add(text("b", 2)); assert_eq!(p.add(text("a", 3)), a); assert_eq!(p.items.len(), 2); assert_eq!(p.items[0].text, "a");
        let b = p.items[1].id; p.pin(b); for i in 0..300 { p.add(text(&format!("x{i}"), 10)); } assert_eq!(p.items.len(), MOST + 1); assert_eq!(p.view(Filter::All, "")[0].id, b);
        p.expire(40 * 86_400_000, 30); assert_eq!(p.items.len(), 1); p.clear(); assert_eq!(p.items.len(), 1);
    }
    #[test]
    fn finds_and_names() {
        let mut p = Pouch::default(); p.add(Item { kind: Kind::Files, files: vec!["C:\\a\\Lease.pdf".into(), "C:\\b.txt".into()], ..Default::default() }); p.add(text("hello", 1));
        assert_eq!(p.view(Filter::All, "lease").len(), 1); assert_eq!(p.view(Filter::Files, "")[0].name(), "Lease.pdf +1"); assert_eq!(p.view(Filter::Code, "").len(), 0);
    }
}
