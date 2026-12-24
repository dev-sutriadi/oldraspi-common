//! Theme and widgets shared by the Ruztpi applications. Nothing here knows about X11: widgets
//! draw into a [`draw::Canvas`] and take key symbols and pointer positions.

pub mod chrome;
pub mod draw;
pub mod scroll;
pub mod tabs;

pub use chrome::{Chrome, Hit, Item, Layout, Menu, State, MENU_H, STATUS_H, TOOL_H};
pub use scroll::{Part, ScrollBar, BAR};
pub use tabs::{Tabs, TABS_H};

/// Indonesian, or English when the locale says so.
pub fn tr(id: &'static str, en: &'static str) -> &'static str {
    static EN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let english = *EN.get_or_init(|| {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
            .is_some_and(|v| v.starts_with("en"))
    });
    if english { en } else { id }
}
