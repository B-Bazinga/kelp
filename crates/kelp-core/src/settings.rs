//! One readable settings file. Unknown or missing fields never break it.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Viz { #[default] Ring, Tide, Kelp }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Motion { #[default] Full, Light, Still }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Place { Left, #[default] Centre, Right }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub set_up: bool,
    pub pebble: bool,
    pub place: Place,
    pub open_on_hover: bool,
    pub hide_in_fullscreen: bool,
    pub shortcut: String,
    pub sounds: bool,
    pub motion: Motion,
    pub motion_on_battery: Motion,
    pub viz: Viz,
    pub record: bool,
    pub react_to_sound: bool,
    pub lyrics: bool,
    pub clipboard: bool,
    pub clipboard_days: u32,
    pub clipboard_skip_apps: Vec<String>,
    pub focus_minutes: u32,
    pub break_minutes: u32,
    pub weather: bool,
    pub city: String,
    pub city_at: Option<(f64, f64)>,
    pub fahrenheit: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            set_up: false, pebble: true, place: Place::Centre, open_on_hover: false, hide_in_fullscreen: true, shortcut: "Alt+Shift+K".into(), sounds: true, motion: Motion::Full, motion_on_battery: Motion::Light,
            viz: Viz::Ring, record: true, react_to_sound: true, lyrics: false, clipboard: true, clipboard_days: 30, clipboard_skip_apps: vec![], focus_minutes: 25, break_minutes: 5, weather: false, city: String::new(), city_at: None, fahrenheit: false,
        }
    }
}
impl Settings {
    pub fn parse(s: &str) -> Settings {
        if let Ok(v) = serde_json::from_str(s) { return v; }
        // One bad value should cost that value, not the whole file.
        let Ok(serde_json::Value::Object(m)) = serde_json::from_str(s) else { return Settings::default() };
        let mut good = serde_json::to_value(Settings::default()).unwrap();
        for (k, v) in m {
            if good.get(&k).is_none() { continue; }
            let mut next = good.clone(); next[&k] = v;
            if serde_json::from_value::<Settings>(next.clone()).is_ok() { good = next; }
        }
        serde_json::from_value(good).unwrap_or_default()
    }
    pub fn to_text(&self) -> String { serde_json::to_string_pretty(self).unwrap() + "\n" }
}

/// Turns "Alt+Shift+K" into (modifiers, virtual key) for RegisterHotKey.
pub fn shortcut(s: &str) -> Option<(u32, u32)> {
    let (mut m, mut key) = (0, None);
    for p in s.split('+').map(|p| p.trim().to_ascii_lowercase()) {
        match p.as_str() {
            "alt" => m |= 1, "ctrl" | "control" => m |= 2, "shift" => m |= 4, "win" => m |= 8, "space" => key = Some(0x20),
            f if f.len() >= 2 && f.starts_with('f') && f[1..].parse::<u32>().is_ok_and(|n| (1..=24).contains(&n)) => key = Some(0x6F + f[1..].parse::<u32>().unwrap()),
            c if c.len() == 1 && c.chars().all(|c| c.is_ascii_alphanumeric()) => key = Some(c.to_ascii_uppercase().as_bytes()[0] as u32),
            _ => return None,
        }
    }
    key.filter(|_| m != 0 && m != 4).map(|k| (m, k))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() { let s = Settings { viz: Viz::Kelp, city: "Porto".into(), ..Default::default() }; assert_eq!(Settings::parse(&s.to_text()), s); }
    #[test]
    fn survives_damage() {
        assert_eq!(Settings::parse("not json"), Settings::default());
        let s = Settings::parse(r#"{"viz":"disco","pebble":false,"new_thing":3}"#);
        assert!(!s.pebble); assert_eq!(s.viz, Viz::Ring);
    }
    #[test]
    fn shortcuts() {
        assert_eq!(shortcut("Alt+Shift+K"), Some((5, 0x4B)));
        assert_eq!(shortcut("ctrl + F9"), Some((2, 0x78)));
        for bad in ["K", "Shift+K", "Alt+", ""] { assert_eq!(shortcut(bad), None); }
    }
}
