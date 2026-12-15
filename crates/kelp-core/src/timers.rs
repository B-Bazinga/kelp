//! Timers are stored as wall-clock times, so sleep, restarts and crashes cannot lose them.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Focus, Break, Countdown, Stopwatch, Alarm }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Timer {
    pub id: u64,
    pub kind: Kind,
    pub name: String,
    /// Full length in ms. Zero for a stopwatch.
    pub total: i64,
    /// Running: the moment it ends, or for a stopwatch the moment it started. Unix ms.
    pub mark: i64,
    /// Paused: time left, or for a stopwatch time passed.
    pub paused: Option<i64>,
}
impl Timer {
    /// Time left, or time passed for a stopwatch.
    pub fn value(&self, now: i64) -> i64 { self.paused.unwrap_or(if self.kind == Kind::Stopwatch { now - self.mark } else { self.mark - now }).max(0) }
    /// 1 when fresh, 0 when finished. A stopwatch stays full.
    pub fn level(&self, now: i64) -> f32 { if self.total <= 0 { 1.0 } else { (self.value(now) as f32 / self.total as f32).clamp(0.0, 1.0) } }
    pub fn running(&self) -> bool { self.paused.is_none() }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Timers { pub list: Vec<Timer>, next: u64, pub rounds: u32, pub day: i64 }

impl Timers {
    pub fn start(&mut self, kind: Kind, name: &str, total: i64, now: i64) -> u64 {
        // One focus session at a time; everything else can run side by side.
        if matches!(kind, Kind::Focus | Kind::Break) { self.list.retain(|t| !matches!(t.kind, Kind::Focus | Kind::Break)); }
        self.next += 1;
        self.list.push(Timer { id: self.next, kind, name: name.into(), total, mark: if kind == Kind::Stopwatch { now } else { now + total }, paused: None });
        self.next
    }
    pub fn get(&self, id: u64) -> Option<&Timer> { self.list.iter().find(|t| t.id == id) }
    pub fn toggle(&mut self, id: u64, now: i64) {
        let Some(t) = self.list.iter_mut().find(|t| t.id == id) else { return };
        match t.paused.take() {
            Some(v) => t.mark = if t.kind == Kind::Stopwatch { now - v } else { now + v },
            None => t.paused = Some(t.value(now)),
        }
    }
    pub fn add(&mut self, id: u64, ms: i64) {
        let Some(t) = self.list.iter_mut().find(|t| t.id == id && t.kind != Kind::Stopwatch) else { return };
        match &mut t.paused { Some(v) => *v += ms, None => t.mark += ms }
        t.total += ms;
    }
    pub fn remove(&mut self, id: u64) { self.list.retain(|t| t.id != id); }
    /// Takes out everything that has ended. `today` is the local day number, for counting focus rounds.
    pub fn finished(&mut self, now: i64, today: i64) -> Vec<Timer> {
        let (done, keep): (Vec<Timer>, Vec<Timer>) = std::mem::take(&mut self.list).into_iter().partition(|t| t.running() && t.kind != Kind::Stopwatch && t.mark <= now);
        self.list = keep;
        if self.day != today { self.day = today; self.rounds = 0; }
        self.rounds += done.iter().filter(|t| t.kind == Kind::Focus).count() as u32;
        done
    }
    /// The one to show: whichever ends soonest, running before paused, stopwatches last.
    pub fn main(&self, now: i64) -> Option<&Timer> { self.list.iter().min_by_key(|t| (!t.running(), t.kind == Kind::Stopwatch, t.value(now))) }
    /// When something needs to happen next.
    pub fn next_end(&self) -> Option<i64> { self.list.iter().filter(|t| t.running() && t.kind != Kind::Stopwatch).map(|t| t.mark).min() }
}

#[derive(Debug, PartialEq)]
pub enum Typed { For(i64, String), At(i64, String) }

/// Reads `25m tea`, `1h30 bread`, `90s`, `1:30`, `10`, `at 17:30 call Mara`, `7:15pm dinner`.
/// `At` holds ms until that time. `since_midnight` is the local time of day in ms.
pub fn typed(s: &str, since_midnight: i64) -> Option<Typed> {
    let s = s.trim();
    let (body, forced) = match s.get(..3) { Some(p) if p.eq_ignore_ascii_case("at ") => (s[3..].trim(), true), _ => (s, false) };
    let (first, rest) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
    let f = first.to_lowercase();
    let name = |d: &str| { let mut c = rest.trim().chars(); match c.next() { Some(a) => a.to_uppercase().collect::<String>() + c.as_str(), None => d.to_string() } };
    let half = f.strip_suffix("pm").map(|x| (x, 12)).or(f.strip_suffix("am").map(|x| (x, 0)));
    if forced || half.is_some() {
        let (t, add) = half.unwrap_or((&f, 0));
        let (h, m) = t.split_once(':').unwrap_or((t, "0"));
        let (mut h, m) = (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?);
        if half.is_some() { if !(1..=12).contains(&h) { return None; } h = h % 12 + add; }
        if !(0..=23).contains(&h) || !(0..=59).contains(&m) { return None; }
        let at = (h * 60 + m) * 60_000;
        return Some(Typed::At(if at > since_midnight { at - since_midnight } else { at + 86_400_000 - since_midnight }, name("Alarm")));
    }
    if let Some((m, sec)) = f.split_once(':') {
        let (m, sec) = (m.parse::<i64>().ok().filter(|m| (0..1000).contains(m))?, sec.parse::<i64>().ok().filter(|s| (0..60).contains(s))?);
        return (m + sec > 0).then(|| Typed::For((m * 60 + sec) * 1000, name("Timer")));
    }
    let (mut ms, mut n, mut unit) = (0i64, String::new(), 0i64);
    for c in f.chars() {
        if c.is_ascii_digit() { n.push(c); continue; }
        if n.is_empty() { if unit > 0 && c.is_ascii_alphabetic() { continue; } return None; } // the rest of "min" or "hours"
        unit = match c { 'h' => 3600, 'm' => 60, 's' => 1, _ => return None };
        ms = ms.checked_add(n.parse::<i64>().ok()?.checked_mul(unit * 1000)?)?; n.clear();
    }
    // A number without a unit means minutes, or the next unit down: 1h30 is an hour and a half.
    if !n.is_empty() { ms = ms.checked_add(n.parse::<i64>().ok()?.checked_mul(if unit == 60 { 1000 } else { 60_000 })?)?; }
    (ms > 0 && ms <= 99 * 3_600_000).then(|| Typed::For(ms, name("Timer")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_pauses_and_survives_sleep() {
        let mut t = Timers::default(); let id = t.start(Kind::Countdown, "Tea", 60_000, 0);
        assert_eq!(t.get(id).unwrap().value(20_000), 40_000);
        t.toggle(id, 20_000); assert_eq!(t.get(id).unwrap().value(900_000), 40_000);
        t.toggle(id, 900_000); assert!(t.finished(939_999, 0).is_empty());
        t = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert_eq!(t.finished(5_000_000, 0).len(), 1); assert!(t.list.is_empty());
    }
    #[test]
    fn one_focus_at_a_time_and_rounds_count() {
        let mut t = Timers::default(); t.start(Kind::Focus, "Focus", 10, 0); t.start(Kind::Focus, "Focus", 10, 0); t.start(Kind::Countdown, "Tea", 10, 0);
        assert_eq!(t.list.len(), 2); t.finished(11, 5); assert_eq!(t.rounds, 1); t.finished(12, 6); assert_eq!(t.rounds, 0);
    }
    #[test]
    fn stopwatch_and_adding_time() {
        let mut t = Timers::default(); let s = t.start(Kind::Stopwatch, "Run", 0, 100); assert_eq!(t.get(s).unwrap().value(5_100), 5_000); assert!(t.finished(i64::MAX, 0).is_empty());
        let c = t.start(Kind::Countdown, "Egg", 1000, 0); t.add(c, 1000); assert_eq!(t.get(c).unwrap().value(0), 2000); assert_eq!(t.main(0).unwrap().id, c);
    }
    #[test]
    fn plain_words() {
        let f = |s: &str| typed(s, 12 * 3_600_000);
        for (s, ms, n) in [("25m tea", 1_500_000, "Tea"), ("1h30 bread", 5_400_000, "Bread"), ("90s", 90_000, "Timer"), ("1:30", 90_000, "Timer"), ("10", 600_000, "Timer"), ("10min écoute", 600_000, "Écoute"), ("2hours", 7_200_000, "Timer")] { assert_eq!(f(s), Some(Typed::For(ms, n.into())), "{s}"); }
        assert_eq!(f("at 13:00 call Mara"), Some(Typed::At(3_600_000, "Call Mara".into())));
        assert_eq!(f("11:00am x"), Some(Typed::At(23 * 3_600_000, "X".into())));
        for bad in ["", "tea", "0", "at 25:00", "13pm", "5x", "99999999999999999999h", "1:75", "é", "at é", "-5:10"] { assert_eq!(f(bad), None, "{bad}"); }
    }
}
