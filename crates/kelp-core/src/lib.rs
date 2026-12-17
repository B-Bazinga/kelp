//! Everything in Kelp that does not touch Windows: motion, timers, the Pouch, agents, lyrics, settings.
pub mod acp;
pub mod activity;
pub mod agents;
pub mod lyrics;
pub mod pouch;
pub mod settings;
pub mod sound;
pub mod spring;
pub mod timers;
pub mod widget;

/// `m:ss`, or `h:mm:ss` from one hour up.
pub fn clock(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// "just now", "4 min", "2 h", "3 days".
pub fn ago(ms: i64) -> String {
    match ms / 60_000 {
        i64::MIN..=0 => "just now".into(),
        m @ 1..=59 => format!("{m} min"),
        m @ 60..=1439 => format!("{} h", m / 60),
        m if m < 2880 => "1 day".into(),
        m => format!("{} days", m / 1440),
    }
}

/// Shortens text to `n` characters, ending in an ellipsis, on one line.
pub fn short(s: &str, n: usize) -> String {
    let one: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() <= n { one } else { one.chars().take(n.saturating_sub(1)).collect::<String>().trim_end().to_string() + "…" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats() {
        assert_eq!(clock(1_104_000), "18:24");
        assert_eq!(clock(3_725_000), "1:02:05");
        assert_eq!(clock(-5), "0:00");
        assert_eq!(ago(59_000), "just now");
        assert_eq!(ago(3 * 3_600_000), "3 h");
        assert_eq!(short("one  two\nthree", 8), "one two…");
    }
}
