//! Copy and paste: words, pictures and files.

use crate::engine::thumb;
use std::{path::PathBuf, sync::Mutex};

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

pub fn text() -> Option<String> {
    with(|c| c.get_text().ok()).filter(|t| !t.trim().is_empty())
}

/// Files copied in the system's own file manager.
pub fn files() -> Vec<PathBuf> {
    with(|c| c.get().file_list().ok()).unwrap_or_default().into_iter().filter(|p| p.exists()).collect()
}

/// A copied picture, written to a file of its own that can be shared.
pub fn picture() -> Option<PathBuf> {
    let picture = with(|c| c.get_image().ok())?;
    let png = thumb::png(picture.width, picture.height, &picture.bytes)?;
    keep(&png, "Picture", "png")
}

/// Words as a file, for what is too long to say.
pub fn note(text: &str) -> Option<PathBuf> {
    keep(text.as_bytes(), "Text", "txt")
}

/// Such files are only wanted for as long as the program runs.
struct Kept(PathBuf);

static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

/// Throws them away.
pub fn forget() {
    if let Some(Kept(dir)) = KEPT.lock().ok().and_then(|mut k| k.take()) {
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn keep(bytes: &[u8], name: &str, ending: &str) -> Option<PathBuf> {
    let mut kept = KEPT.lock().ok()?;
    if kept.is_none() {
        // A name nobody can guess, and readable by nobody else.
        let dir = std::env::temp_dir().join(format!("sluice-{:016x}", oz_net::random_u64()));
        let mut make = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
        make.create(&dir).ok()?;
        *kept = Some(Kept(dir));
    }
    let dir = &kept.as_ref()?.0;
    let path = (1..10_000).map(|n| dir.join(format!("{name} {n}.{ending}"))).find(|p| !p.exists())?;
    std::fs::write(&path, bytes).ok()?;
    Some(path)
}
