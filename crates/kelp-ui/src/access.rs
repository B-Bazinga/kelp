//! Screen reader support. Every widget the frame reported becomes a node that Narrator and NVDA can read and press.
use crate::{host::defer, ui::{Memory, Role as Kind}};
use accesskit::{Action, ActionHandler, ActionRequest, ActivationHandler, Live, Node, NodeId, Rect, Role, Toggled, TreeId, TreeInfo, TreeUpdate};
use accesskit_windows::{Adapter, HWND as Hwnd, LPARAM as Lp, LRESULT as Lr, WPARAM as Wp};
use std::sync::{Arc, Mutex};
use windows::Win32::{Foundation::{HWND, LPARAM, WPARAM}, UI::WindowsAndMessaging::{PostMessageW, WM_APP}};

/// Posted when an assistive tool asks for something, so that a frame runs and sees it.
pub const ASKED: u32 = WM_APP + 77;
const ROOT: NodeId = NodeId(0);
type Asks = Arc<Mutex<Vec<(u64, bool)>>>;
struct Hear { asks: Asks, hwnd: isize }
impl ActionHandler for Hear {
    /// May run on any thread.
    fn do_action(&mut self, r: ActionRequest) {
        let press = match r.action { Action::Click => true, Action::Focus => false, _ => return };
        if let Ok(mut a) = self.asks.lock() { a.push((r.target_node.0, press)); } unsafe { let _ = PostMessageW(Some(HWND(self.hwnd as _)), ASKED, WPARAM(0), LPARAM(0)); }
    }
}
struct First(Option<TreeUpdate>);
impl ActivationHandler for First { fn request_initial_tree(&mut self) -> Option<TreeUpdate> { self.0.take() } }

pub struct Access { a: Adapter, asks: Asks }
impl Access {
    pub fn new(h: HWND) -> Access { let asks = Asks::default(); Access { a: Adapter::new(Hwnd(h.0), false, Hear { asks: asks.clone(), hwnd: h.0 as isize }), asks } }
    /// Passes on what assistive tools asked for since the last frame.
    pub fn take(&mut self, m: &mut Memory) { if let Ok(mut a) = self.asks.lock() { for (id, press) in a.drain(..) { if press { m.clicks.push(id); } else { m.focus = Some(id); m.ring = true; } } } }
    pub fn update(&mut self, m: &Memory, title: &str, k: f32, at: (i32, i32)) { if let Some(e) = self.a.update_if_active(|| tree(m, title, k, at)) { defer(move || e.raise()); } }
    pub fn object(&mut self, w: WPARAM, l: LPARAM, m: &Memory, title: &str, k: f32, at: (i32, i32)) -> Option<impl FnOnce() -> isize + use<>> { let r = self.a.handle_wm_getobject(Wp(w.0), Lp(l.0), &mut First(Some(tree(m, title, k, at))))?; Some(move || { let r: Lr = r.into(); r.0 }) }
    pub fn focus(&mut self, on: bool) { if let Some(e) = self.a.update_window_focus_state(on) { defer(move || e.raise()); } }
}

fn tree(m: &Memory, title: &str, k: f32, at: (i32, i32)) -> TreeUpdate {
    let mut root = Node::new(Role::Window); root.set_label(title); let mut kids: Vec<NodeId> = vec![]; let mut nodes = vec![];
    for n in &m.nodes {
        let id = NodeId(n.id); if n.id == 0 || kids.contains(&id) { continue; } kids.push(id);
        let mut x = Node::new(match n.role { Kind::Button => Role::Button, Kind::Switch => Role::Switch, Kind::Slider => Role::Slider, Kind::Field => Role::TextInput, Kind::Tab => Role::Tab, Kind::Text => Role::Label, Kind::Radio => Role::RadioButton, Kind::Check => Role::CheckBox });
        x.set_label(n.label.as_str()); if !n.value.is_empty() { x.set_value(n.value.as_str()); }
        if let Some(on) = n.on { if n.role == Kind::Tab { x.set_selected(on); } else { x.set_toggled(if on { Toggled::True } else { Toggled::False }); } }
        let f = |v: f32, o: i32| (v * k) as f64 - o as f64; x.set_bounds(Rect { x0: f(n.rect.0, at.0), y0: f(n.rect.1, at.1), x1: f(n.rect.0 + n.rect.2, at.0), y1: f(n.rect.1 + n.rect.3, at.1) });
        x.add_action(Action::Focus); if n.role != Kind::Text { x.add_action(Action::Click); }
        // The closed island changes by itself, so its news is read out.
        if n.id == crate::ui::id("pill") { x.set_live(Live::Polite); } nodes.push((id, x));
    }
    let focus = m.focus.map(NodeId).filter(|f| kids.contains(f)).unwrap_or(ROOT); root.set_children(kids); nodes.push((ROOT, root)); TreeUpdate { nodes, tree: Some(TreeInfo::new(ROOT)), tree_id: TreeId::ROOT, focus }
}
