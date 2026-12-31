//! Copy and paste, for share codes and invites.

use std::sync::Mutex;

/// (Kept open: on Linux what was copied is gone once its owner is.)
static CLIPBOARD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut arboard::Clipboard) -> Option<T>) -> Option<T> {
    let mut slot = CLIPBOARD.lock().ok()?;
    if slot.is_none() {
        *slot = arboard::Clipboard::new().ok();
    }
    f(slot.as_mut()?)
}

pub fn copy(text: &str) -> bool {
    with(|c| c.set_text(text.to_string()).ok()).is_some()
}

pub fn paste() -> Option<String> {
    with(|c| c.get_text().ok()).filter(|t| !t.trim().is_empty())
}
