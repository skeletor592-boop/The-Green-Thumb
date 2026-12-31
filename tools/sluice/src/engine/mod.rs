//! Everything but the screen: finding friends, talking and moving files. It runs on threads of
//! its own, so the picture never waits for it and it never waits for the picture.
//!
//! * [`room`] who is here and what is shared; all decisions are made there
//! * [`flow`] moves the files
//! * [`line`](mod@line) the socket, [`trust`] who gets in, [`words`] what is said, [`disk`] the files

pub mod disk;
pub mod flow;
pub mod line;
pub mod room;
pub mod seal;
pub mod thumb;
pub mod trust;
pub mod words;

use room::{Cmd, Event, Note, Setup, View};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

pub struct Engine {
    notes: UnboundedSender<Note>,
    shown: Arc<Mutex<Arc<View>>>,
    events: Arc<Mutex<VecDeque<Event>>>,
    /// Taken when it stops.
    threads: Option<tokio::runtime::Runtime>,
}

impl Engine {
    pub fn start(setup: Setup) -> std::io::Result<Self> {
        let threads = tokio::runtime::Builder::new_multi_thread().thread_name("sluice").max_blocking_threads(32).enable_all().build()?;
        let (notes, inbox) = unbounded_channel();
        let (shown, events) = (Arc::default(), Arc::default());
        threads.spawn(room::run(setup, notes.clone(), inbox, Arc::clone(&shown), Arc::clone(&events)));
        Ok(Self { notes, shown, events, threads: Some(threads) })
    }

    pub fn tell(&self, cmd: Cmd) {
        let _ = self.notes.send(Note::Cmd(cmd));
    }

    pub fn view(&self) -> Arc<View> {
        self.shown.lock().map(|v| v.clone()).unwrap_or_default()
    }

    /// What happened since the last call.
    pub fn events(&self) -> Vec<Event> {
        self.events.lock().map(|mut e| e.drain(..).collect()).unwrap_or_default()
    }
}

impl Drop for Engine {
    /// Says goodbye, so friends see at once that we left.
    fn drop(&mut self) {
        let (done, told) = tokio::sync::oneshot::channel();
        let _ = self.notes.send(Note::Quit(done));
        if let Some(threads) = self.threads.take() {
            let _ = threads.block_on(async { tokio::time::timeout(Duration::from_millis(1_000), told).await });
            threads.shutdown_timeout(Duration::from_millis(500));
        }
    }
}
