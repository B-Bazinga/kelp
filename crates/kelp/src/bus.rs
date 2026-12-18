//! How background threads reach the interface.
use crate::media::Player;
use kelp_core::{agents::Agent, lyrics::Line, pouch::Item};
use std::sync::{atomic::{AtomicIsize, Ordering::Relaxed}, mpsc::{channel, Receiver, Sender}, Arc};
use windows::Win32::{Foundation::{HWND, LPARAM, WPARAM}, UI::WindowsAndMessaging::{PostMessageW, WM_APP}};

pub const POLL: u32 = WM_APP + 1;
pub enum Event {
    Media(Vec<Player>), Voices(Vec<crate::media::Voice>), /** None when nobody answered. */ Lyrics(String, Option<Vec<Line>>), Weather(Weather), City(Option<(String, f64, f64)>),
    Drag(bool), Dropped(Option<Item>),
    /// A picture from the clipboard is unpacked. Or one from the Pouch is ready for the clipboard, and maybe to be pasted. Or the small view of one is.
    Copied(Option<Item>), Ready(Option<crate::clip::Ready>, bool), Thumb(u64, Option<kelp_ui::Pixels>),
    /// A hook spoke. The sender carries the answer back when the hook is waiting for one.
    Hook(Agent, serde_json::Value, Vec<u32>, isize, Option<Sender<Reply>>, u64), HookGone(u64),
    Acp(u64, crate::acp::Said), Command(String),
    /// The camera has a new picture, or could not start.
    Camera(Option<String>),
    /// A photo or screenshot is in the Pouch and, maybe, in a file.
    Captured(Option<(Item, Option<String>)>, bool),
    /// How much of an agent's plan is left.
    Quota(Agent, crate::ask::Answer),
    /// An answer for a widget: its id, the name it wants, the address, and what came back.
    Got(String, String, String, Option<serde_json::Value>),
    Made(u64, Result<Box<kelp_core::widget::Widget>, String>), Library(Option<Vec<kelp_core::widget::Widget>>),
    /// The music players on this PC.
    Players(Vec<kelp_core::settings::Seen>),
    /// A picture of their own, ready to hang behind the music.
    Scene(u64, Option<Box<kelp_ui::stage::Stage>>),
    /// The close button of a playing window was pressed.
    Closing(isize),
    /// The icon of a music player, as Windows shows it.
    Logo(String, Option<kelp_ui::Pixels>),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reply { Yes, No, Terminal }
#[derive(Clone, Debug, PartialEq)]
pub struct Weather { pub temp: f32, pub code: i32, pub high: f32, pub low: f32, pub night: bool }

#[derive(Clone)]
pub struct Bus { tx: Sender<Event>, to: Arc<AtomicIsize> }
impl Bus {
    pub fn new() -> (Bus, Receiver<Event>) { let (tx, rx) = channel(); (Bus { tx, to: Arc::new(AtomicIsize::new(0)) }, rx) }
    pub fn aim(&self, h: HWND) { self.to.store(h.0 as isize, Relaxed); self.nudge(); }
    pub fn send(&self, e: Event) { let _ = self.tx.send(e); self.nudge(); }
    fn nudge(&self) { let h = self.to.load(Relaxed); if h != 0 { unsafe { let _ = PostMessageW(Some(HWND(h as _)), POLL, WPARAM(0), LPARAM(0)); } } }
}
