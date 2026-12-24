//! Theme and widgets shared by the Ruztpi applications. Nothing here knows about X11: widgets
//! draw into a [`draw::Canvas`] and take key symbols and pointer positions.

pub mod chrome;
pub mod draw;
pub mod scroll;
pub mod tabs;

pub use chrome::{Chrome, Hit, Item, Layout, Menu, State, MENU_H, STATUS_H, TOOL_H};
pub use scroll::{Part, ScrollBar, BAR};
pub use tabs::{Tabs, TABS_H};

/// Indonesian, or English when the locale says so. New texts belong in a language file
/// instead: see the `ruztpi-text` crate.
pub fn tr(id: &'static str, en: &'static str) -> &'static str {
    if ruztpi_text::lang() == "en" { en } else { id }
}
