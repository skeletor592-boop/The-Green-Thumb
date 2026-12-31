//! Sounds that are made when they are first wanted, on other threads, so that nothing has to be
//! waited for. A game says what its sounds are ([`Cue`]) and how each is made.

use crate::band::Sample;
use std::{
    collections::HashMap,
    hash::Hash,
    sync::{Arc, Condvar, Mutex, atomic::{AtomicBool, Ordering}},
};

/// The name of a sound: usually an enum of everything a game can make heard.
pub trait Cue: Copy + Eq + Hash + Send + Sync + 'static {
    /// How many ways of making it there are, so that none is heard twice together.
    fn takes(self) -> u32 {
        1
    }
    /// Makes one of them, at [`crate::tone::RATE`]; see [`crate::tone::Tape`].
    fn draw(self, take: u32) -> Vec<i16>;
}

/// Sounds, made by other hands when they are first wanted, and kept.
///
/// The threads that make them stop when it is dropped.
pub struct Shelf<C>(Arc<Bench<C>>);

/// What the shelf and those who make sounds for it share.
struct Bench<C> {
    made: Mutex<HashMap<(C, u32), Option<Arc<Sample>>>>,
    asked: Mutex<Vec<(C, u32)>>,
    bell: Condvar,
    closed: AtomicBool,
}

impl<C> Drop for Shelf<C> {
    fn drop(&mut self) {
        // Said while holding the list, or someone about to wait for the bell would not hear it.
        let _asked = self.0.asked.lock();
        self.0.closed.store(true, Ordering::Relaxed);
        self.0.bell.notify_all();
    }
}

impl<C: Cue> Shelf<C> {
    /// With this many threads making them.
    pub fn open(hands: usize) -> Arc<Self> {
        let bench = Arc::new(Bench::<C> { made: Mutex::default(), asked: Mutex::default(), bell: Condvar::new(), closed: AtomicBool::new(false) });
        for _ in 0..hands.max(1) {
            let s = bench.clone();
            std::thread::Builder::new().name("sound".into()).spawn(move || loop {
                let next = {
                    let mut asked = s.asked.lock().expect("nobody drops this");
                    loop {
                        if s.closed.load(Ordering::Relaxed) {
                            return;
                        }
                        // The last asked for is the most wanted.
                        if let Some(job) = asked.pop() {
                            break job;
                        }
                        asked = s.bell.wait(asked).expect("nobody drops this");
                    }
                };
                let sample = Arc::new(Sample { data: next.0.draw(next.1), note: 0.0, round: None });
                s.made.lock().expect("nobody drops this").insert(next, Some(sample));
            }).ok();
        }
        Arc::new(Self(bench))
    }

    /// Has these made, in this order.
    pub fn want(&self, cues: &[C]) {
        let mut new = Vec::new();
        {
            let mut made = self.0.made.lock().expect("nobody drops this");
            for c in cues {
                for t in 0..c.takes() {
                    made.entry((*c, t)).or_insert_with(|| {
                        new.push((*c, t));
                        None
                    });
                }
            }
        }
        if !new.is_empty() {
            new.reverse();
            self.0.asked.lock().expect("nobody drops this").extend(new);
            self.0.bell.notify_all();
        }
    }

    /// One of the ways it can sound; nothing, if it has not been made yet, but it soon will be.
    pub fn take(&self, cue: C, chance: u32) -> Option<Arc<Sample>> {
        let n = cue.takes();
        {
            let made = self.0.made.lock().expect("nobody drops this");
            for i in 0..n {
                if let Some(Some(s)) = made.get(&(cue, (chance + i) % n)) {
                    return Some(s.clone());
                }
            }
        }
        self.want(&[cue]);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    struct Click;
    impl Cue for Click {
        fn draw(self, _: u32) -> Vec<i16> {
            vec![1]
        }
    }

    #[test]
    fn who_makes_sounds_goes_when_the_shelf_does() {
        let shelf = Shelf::open(2);
        let bench = Arc::downgrade(&shelf.0);
        shelf.want(&[Click]);
        drop(shelf);
        let began = Instant::now();
        while bench.strong_count() > 0 {
            assert!(began.elapsed() < Duration::from_secs(5), "they are still waiting for work");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
