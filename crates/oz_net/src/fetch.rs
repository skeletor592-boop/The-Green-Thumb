//! A large file from the web, onto the disk, on a thread of its own.

use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU64, Ordering}},
    time::Duration,
};

/// So long the other side may be silent.
const PATIENCE: Duration = Duration::from_secs(30);
/// So much is read at once.
const BITE: usize = 64 * 1024;

#[derive(Default)]
struct State {
    here: AtomicU64,
    all: AtomicU64,
    stop: AtomicBool,
    end: Mutex<Option<Result<PathBuf, String>>>,
}

/// A file on its way. Letting go of it gives it up.
pub struct Fetch(Arc<State>);

impl Fetch {
    /// Begins to fetch an `https` address into a file. Until all of it is there it has another name,
    /// so that half a file is never taken for a whole one.
    pub fn begin(address: &str, to: &Path) -> Self {
        let state = Arc::new(State::default());
        let (s, address, to) = (state.clone(), address.to_string(), to.to_path_buf());
        std::thread::spawn(move || {
            let part = to.with_extension("part");
            let end = load(&s, &address, &part).and_then(|()| fs::rename(&part, &to)).map(|()| to);
            if end.is_err() {
                let _ = fs::remove_file(&part);
            }
            if let Ok(mut e) = s.end.lock() {
                *e = Some(end.map_err(|e| e.to_string()));
            }
        });
        Self(state)
    }

    /// How much of it is here, 0 to 1; nothing if nobody said how large it is.
    pub fn share(&self) -> Option<f32> {
        let all = self.0.all.load(Ordering::Relaxed);
        (all > 0).then(|| (self.0.here.load(Ordering::Relaxed) as f64 / all as f64).min(1.0) as f32)
    }

    /// Where it is, or what went wrong, once it is over.
    pub fn end(&self) -> Option<Result<PathBuf, String>> {
        self.0.end.lock().ok()?.clone()
    }
}

impl Drop for Fetch {
    fn drop(&mut self) {
        self.0.stop.store(true, Ordering::Relaxed);
    }
}

fn load(s: &State, address: &str, part: &Path) -> io::Result<()> {
    if !address.starts_with("https://") {
        return Err(io::Error::other("only https addresses are fetched"));
    }
    if let Some(folder) = part.parent() {
        fs::create_dir_all(folder)?;
    }
    let answer = crate::rendezvous::caller(PATIENCE).get(address).call().map_err(io::Error::other)?;
    s.all.store(answer.body().content_length().unwrap_or(0), Ordering::Relaxed);
    let (mut from, mut to) = (answer.into_body().into_reader(), fs::File::create(part)?);
    let mut bite = vec![0; BITE];
    loop {
        if s.stop.load(Ordering::Relaxed) {
            return Err(io::Error::other("given up"));
        }
        let n = from.read(&mut bite)?;
        if n == 0 {
            break;
        }
        to.write_all(&bite[..n])?;
        s.here.fetch_add(n as u64, Ordering::Relaxed);
    }
    let (here, all) = (s.here.load(Ordering::Relaxed), s.all.load(Ordering::Relaxed));
    if all > 0 && here != all { Err(io::ErrorKind::UnexpectedEof.into()) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_cannot_be_fetched_leaves_nothing_behind() {
        let to = std::env::temp_dir().join(format!("oz_fetch_{}.bin", std::process::id()));
        for address in ["http://127.0.0.1:9/x", "https://127.0.0.1:9/x"] {
            let f = Fetch::begin(address, &to);
            let end = (0..200).find_map(|_| f.end().or_else(|| { std::thread::sleep(Duration::from_millis(50)); None }));
            assert!(matches!(end, Some(Err(_))), "{address}: {end:?}");
            assert!(!to.exists() && !to.with_extension("part").exists());
        }
    }
}
