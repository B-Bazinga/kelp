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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_lines() {
        let l = parse("[ar:Marrow Bay]\n[00:10.50]Rope on the mooring\n[00:01.00][00:20.00] Again\n[00:30]\nnoise");
        assert_eq!(l.len(), 4); assert_eq!(l[1], Line { at: 10_500, text: "Rope on the mooring".into() }); assert_eq!(l[3].text, "♪");
        assert_eq!(at(&l, 500), None); assert_eq!(at(&l, 10_500), Some(1)); assert_eq!(at(&l, 99_000), Some(3));
    }
}
