//! Timed lyrics in the common LRC format.
#[derive(Clone, Debug, PartialEq)]
pub struct Line { pub at: i64, pub text: String }

pub fn parse(s: &str) -> Vec<Line> {
    let mut out = vec![];
    for l in s.lines() {
        let (mut rest, mut at) = (l.trim(), vec![]);
        while let Some((tag, r)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            if let Some((m, s)) = tag.split_once(':') { if let (Ok(m), Ok(s)) = (m.parse::<i64>(), s.parse::<f64>()) { at.push(m * 60_000 + (s * 1000.0).round() as i64); } }
            rest = r.trim();
        }
        for a in at { out.push(Line { at: a, text: if rest.is_empty() { "♪".into() } else { rest.into() } }); }
    }
    out.sort_by_key(|l| l.at); out
}
/// The line being sung at `pos` ms. None before the first.
pub fn at(lines: &[Line], pos: i64) -> Option<usize> { lines.partition_point(|l| l.at <= pos).checked_sub(1) }

/// Takes out what video sites add to a name: "(Official Video)", "[4K]", "ft. Someone", "| Some Film".
fn plain(s: &str) -> String {
    const EXTRA: [&str; 19] = ["official", "video", "audio", "lyric", "visuali", "full song", "4k", "hd", "hq", "m/v", "mv", "remaster", "feat", "ft.", "ft ", "prod", "explicit", "color coded", "with "];
    let has = |t: &str| { let t = t.trim().to_lowercase(); EXTRA.iter().any(|e| if e.len() < 3 { t.split(|c: char| !c.is_alphanumeric()).any(|w| w == *e) } else { t.contains(e) }) };
    let mut out = String::new(); let mut rest = s.split(['|', '｜']).next().unwrap_or(s);
    while let Some(a) = rest.find(['(', '[', '【']) { let Some(b) = rest[a..].find([')', ']', '】']).map(|b| a + b) else { break }; let end = b + rest[b..].chars().next().map_or(1, char::len_utf8); out += &rest[..a]; if !has(&rest[a..b]) { out += &rest[a..end]; } rest = &rest[end..]; } out += rest;
    let low = out.to_lowercase(); if low.len() == out.len() { if let Some(i) = [" feat. ", " ft. ", " feat ", " ft ", " official ", " full song", " lyrics", " lyrical"].iter().filter_map(|e| low.find(e)).filter(|i| *i > 0).min() { out.truncate(i); } }
    out.trim_matches(|c: char| c.is_whitespace() || "\"'“”-–".contains(c)).split_whitespace().collect::<Vec<_>>().join(" ")
}
/// What a song may be called in a list of lyrics, as title and artist, the likeliest first.
pub fn guesses(title: &str, artist: &str) -> Vec<(String, String)> {
    let mut a = plain(artist.trim_end_matches(" - Topic")); for e in ["VEVO", "Vevo", " Official"] { if let Some(s) = a.strip_suffix(e) { a = s.trim().to_string(); } }
    let t = plain(title); let mut v = vec![(t.clone(), a)]; if let Some((l, r)) = t.split_once(" - ").or_else(|| t.split_once(" – ")) { let (l, r) = (plain(l), plain(r)); v.push((r.clone(), l.clone())); v.push((l, r)); }
    v.retain(|g| !g.0.is_empty() && !g.1.is_empty()); v.dedup(); v
}
/// Lyrics only fit a recording of the same length, give or take a breath, in seconds. 0 means that nobody knows it.
pub fn fits(theirs: f64, ours: f64) -> bool { ours < 30.0 || (theirs - ours).abs() <= 3.5 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guesses_names() {
        let g = |t, a| guesses(t, a).into_iter().map(|g| format!("{} / {}", g.0, g.1)).collect::<Vec<_>>();
        assert_eq!(g("The Weeknd - Blinding Lights (Official Video)", "TheWeekndVEVO")[1], "Blinding Lights / The Weeknd"); assert_eq!(g("Shape of You", "Ed Sheeran - Topic"), ["Shape of You / Ed Sheeran"]);
        assert_eq!(g("Tum Hi Ho Full Song | Aashiqui 2 | Arijit Singh", "T-Series"), ["Tum Hi Ho / T-Series"]); assert_eq!(g("Stay (with Justin Bieber) [Official Audio]", "The Kid LAROI"), ["Stay / The Kid LAROI"]);
        assert_eq!(g("(I Can't Get No) Satisfaction", "The Rolling Stones"), ["(I Can't Get No) Satisfaction / The Rolling Stones"]); assert_eq!(g("Amélie (4K)", "Ünal ft. Ø"), ["Amélie / Ünal"]); assert!(g("", "x").is_empty()); assert_eq!(g("Help (", "The Beatles").len(), 1);
        assert!(fits(200.0, 202.0) && !fits(200.0, 263.0) && fits(200.0, 0.0));
    }
    #[test]
    fn reads_lines() {
        let l = parse("[ar:Marrow Bay]\n[00:10.50]Rope on the mooring\n[00:01.00][00:20.00] Again\n[00:30]\nnoise");
        assert_eq!(l.len(), 4); assert_eq!(l[1], Line { at: 10_500, text: "Rope on the mooring".into() }); assert_eq!(l[3].text, "♪");
        assert_eq!(at(&l, 500), None); assert_eq!(at(&l, 10_500), Some(1)); assert_eq!(at(&l, 99_000), Some(3));
    }
}
