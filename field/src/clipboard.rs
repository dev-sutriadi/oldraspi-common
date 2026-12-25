//! The X clipboard, over a connection of its own so that applications need no code for it.
//! Without an X server the text stays inside the program.

use std::{
    sync::Mutex,
    time::{Duration, Instant},
};
use x11rb::{
    connection::Connection,
    protocol::{
        xproto::{
            Atom, AtomEnum, ConnectionExt, CreateWindowAux, EventMask, PropMode, SelectionNotifyEvent, Window,
            WindowClass, SELECTION_NOTIFY_EVENT,
        },
        Event,
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
    CURRENT_TIME,
};

/// The last text copied here, for when there is no X server.
static LOCAL: Mutex<String> = Mutex::new(String::new());

struct Board {
    conn: RustConnection,
    win: Window,
    clipboard: Atom,
    utf8: Atom,
    targets: Atom,
    property: Atom,
}

fn board() -> Option<Board> {
    // Tests must not touch the clipboard of whoever runs them.
    if cfg!(test) {
        return None;
    }
    let (conn, screen) = x11rb::connect(None).ok()?;
    let root = conn.setup().roots[screen].root;
    let win = conn.generate_id().ok()?;
    conn.create_window(0, win, root, 0, 0, 1, 1, 0, WindowClass::INPUT_ONLY, 0, &CreateWindowAux::new()).ok()?;
    let atom = |name: &[u8]| Some(conn.intern_atom(false, name).ok()?.reply().ok()?.atom);
    let clipboard = atom(b"CLIPBOARD")?;
    let utf8 = atom(b"UTF8_STRING")?;
    let targets = atom(b"TARGETS")?;
    let property = atom(b"RUZTPI_CLIPBOARD")?;
    Some(Board { conn, win, clipboard, utf8, targets, property })
}

/// Offers `text` to other programs until something else is copied.
fn serve(b: Board, text: String) {
    while let Ok(event) = b.conn.wait_for_event() {
        match event {
            Event::SelectionRequest(r) => {
                // Old requestors name no property and expect the target's.
                let property = if r.property == x11rb::NONE { r.target } else { r.property };
                let sent = if r.target == b.targets {
                    let offered = [b.targets, b.utf8];
                    b.conn.change_property32(PropMode::REPLACE, r.requestor, property, AtomEnum::ATOM, &offered).is_ok()
                } else if r.target == b.utf8 || r.target == Atom::from(AtomEnum::STRING) {
                    b.conn.change_property8(PropMode::REPLACE, r.requestor, property, r.target, text.as_bytes()).is_ok()
                } else {
                    false
                };
                let notify = SelectionNotifyEvent {
                    response_type: SELECTION_NOTIFY_EVENT,
                    sequence: 0,
                    time: r.time,
                    requestor: r.requestor,
                    selection: r.selection,
                    target: r.target,
                    property: if sent { property } else { x11rb::NONE },
                };
                if b.conn.send_event(false, r.requestor, EventMask::NO_EVENT, notify).is_err() || b.conn.flush().is_err() {
                    return;
                }
            }
            Event::SelectionClear(_) => return,
            _ => {}
        }
    }
}

/// Puts `text` on the clipboard.
pub fn copy(text: &str) {
    if let Ok(mut local) = LOCAL.lock() {
        *local = text.to_string();
    }
    let Some(b) = board() else { return };
    // Owned before this returns, so that pasting right away finds it.
    let owned = b.conn.set_selection_owner(b.win, b.clipboard, CURRENT_TIME).is_ok()
        && b.conn.get_selection_owner(b.clipboard).ok().and_then(|c| c.reply().ok()).is_some_and(|r| r.owner == b.win);
    if owned {
        let text = text.to_string();
        std::thread::spawn(move || serve(b, text));
    }
}

/// What the clipboard holds. `None` if its owner has no text or does not answer.
fn fetch(b: &Board) -> Option<String> {
    b.conn.convert_selection(b.win, b.clipboard, b.utf8, b.property, CURRENT_TIME).ok()?;
    b.conn.flush().ok()?;
    let end = Instant::now() + Duration::from_millis(1500);
    while Instant::now() < end {
        match b.conn.poll_for_event().ok()? {
            Some(Event::SelectionNotify(n)) => {
                if n.property == x11rb::NONE {
                    return None;
                }
                let r = b.conn.get_property(true, b.win, b.property, AtomEnum::ANY, 0, 1024).ok()?.reply().ok()?;
                return Some(String::from_utf8_lossy(&r.value).into_owned());
            }
            Some(_) => {}
            None => std::thread::sleep(Duration::from_millis(5)),
        }
    }
    None
}

/// The text on the clipboard.
pub fn paste() -> String {
    let local = || LOCAL.lock().map(|l| l.clone()).unwrap_or_default();
    let Some(b) = board() else { return local() };
    let owner = b.conn.get_selection_owner(b.clipboard).ok().and_then(|c| c.reply().ok()).map(|r| r.owner);
    match owner {
        // Nobody owns it, for instance after the program that copied was closed.
        Some(x11rb::NONE) | None => local(),
        _ => fetch(&b).unwrap_or_default(),
    }
}
