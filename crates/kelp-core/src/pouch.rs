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
    /// `q` is in small letters. An empty one is in everything.
    fn has(&self, q: &str) -> bool { q.is_empty() || self.text.to_lowercase().contains(q) || self.files.iter().any(|p| p.to_lowercase().contains(q)) }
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
pub struct Pouch { pub items: Vec<Item>, next: u64, /** What was taken out last, and where it lay, until it is too late to bring it back. */ #[serde(skip)] gone: Vec<(usize, Item)> }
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
    pub fn remove(&mut self, id: u64) -> bool { self.take(|i| i.id == id) > 0 }
    /// Takes out everything that `what` picks and remembers it for `undo`. Returns how many.
    fn take(&mut self, what: impl Fn(&Item) -> bool) -> usize {
        if !self.items.iter().any(&what) { return 0; } self.gone.clear(); let all = std::mem::take(&mut self.items);
        for (n, i) in all.into_iter().enumerate() { if what(&i) { self.gone.push((n, i)); } else { self.items.push(i); } } self.gone.len()
    }
    /// Puts back what was taken out last, where it was.
    pub fn undo(&mut self) -> usize { let g = std::mem::take(&mut self.gone); let n = g.len(); for (at, i) in g { if !self.items.iter().any(|o| o.kind == i.kind && o.text == i.text && o.files == i.files && o.image == i.image) { self.items.insert(at.min(self.items.len()), i); } } n }
    /// What `undo` would bring back.
    pub fn gone(&self) -> usize { self.gone.len() }
    /// Forgets it for good.
    pub fn forget(&mut self) -> bool { !std::mem::take(&mut self.gone).is_empty() }
    /// Whether this picture still belongs to something, or might again.
    pub fn uses(&self, image: &str) -> bool { self.items.iter().chain(self.gone.iter().map(|g| &g.1)).any(|i| i.image.as_deref() == Some(image)) }
    pub fn get(&self, id: u64) -> Option<&Item> { self.items.iter().find(|i| i.id == id) }
    pub fn pin(&mut self, id: u64) { if let Some(i) = self.items.iter_mut().find(|i| i.id == id) { i.pinned = !i.pinned; } }
    /// Takes out what `view` shows for the same section and search. Pinned things stay. Returns how many went.
    pub fn clear(&mut self, f: Filter, find: &str) -> usize { let q = find.trim().to_lowercase(); self.take(|i| !i.pinned && i.fits(f) && i.has(&q)) }
    /// Pinned first, then newest first.
    pub fn view(&self, f: Filter, find: &str) -> Vec<&Item> {
        let q = find.trim().to_lowercase();
        let mut v: Vec<&Item> = self.items.iter().filter(|i| i.fits(f) && i.has(&q)).collect();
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
        p.expire(40 * 86_400_000, 30); assert_eq!(p.items.len(), 1); assert_eq!(p.clear(Filter::All, ""), 0); assert_eq!(p.items.len(), 1);
    }
    #[test]
    fn clears_one_section_and_brings_it_back() {
        let mut p = Pouch::default(); for (i, s) in ["note one", "#FF5A1F", "note two", "cargo build --release", "https://example.com/abc"].iter().enumerate() { p.add(text(s, i as i64)); }
        p.add(Item { kind: Kind::Image, image: Some("clips/a.bin".into()), ..Default::default() }); let all = p.items.clone(); let texts = |p: &Pouch| p.view(Filter::Text, "").len();
        assert_eq!(p.clear(Filter::Text, ""), 3); assert_eq!((texts(&p), p.items.len(), p.gone()), (0, 3, 3)); assert_eq!(p.undo(), 3); assert_eq!(p.items, all); assert_eq!(p.undo(), 0);
        assert_eq!(p.clear(Filter::All, "note"), 2); p.undo(); let one = p.view(Filter::Text, "note one")[0].id; p.pin(one); assert_eq!(p.clear(Filter::Text, ""), 2); assert_eq!(texts(&p), 1); p.undo();
        assert_eq!(p.clear(Filter::Files, ""), 1); assert!(p.uses("clips/a.bin")); assert!(p.forget()); assert!(!p.uses("clips/a.bin") && !p.forget() && p.undo() == 0);
        // Something copied again meanwhile is not there twice.
        assert_eq!(p.clear(Filter::Colours, ""), 1); p.add(text("#FF5A1F", 9)); p.undo(); assert_eq!(p.view(Filter::Colours, "").len(), 1); assert!(p.remove(one) && !p.remove(one));
    }
    #[test]
    fn finds_and_names() {
        let mut p = Pouch::default(); p.add(Item { kind: Kind::Files, files: vec!["C:\\a\\Lease.pdf".into(), "C:\\b.txt".into()], ..Default::default() }); p.add(text("hello", 1));
        assert_eq!(p.view(Filter::All, "lease").len(), 1); assert_eq!(p.view(Filter::Files, "")[0].name(), "Lease.pdf +1"); assert_eq!(p.view(Filter::Code, "").len(), 0);
    }
}
