//! Kelp's own small interface kit: a Direct2D painter, pixel sprites, widgets and windows.
//! Shared by the app and the installer.
#![allow(clippy::too_many_arguments, clippy::missing_safety_doc)]
pub mod gfx;
pub mod host;
pub mod icons;
pub mod record;
pub mod scene;
pub mod sprites;
pub mod stage;
pub mod theme;
pub mod ui;
pub use gfx::{Align, Font, Painter, Pixels, Style};
pub use ui::{Id, Input, Key, Ui};
pub mod access;
