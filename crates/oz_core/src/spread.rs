//! Shares a big job out over the processor's cores.

use std::sync::atomic::{AtomicUsize, Ordering};

/// `make(0), make(1), ... make(n - 1)`, in that order, worked out on every core at once.
pub fn spread<T: Send>(n: usize, make: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let hands = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    if hands == 1 || n < 2 {
        return (0..n).map(make).collect();
    }
    // Dealt out in small runs, as some stretches take far longer than others.
    let run = n.div_ceil(hands * 16).max(1);
    let next = AtomicUsize::new(0);
    let mut done: Vec<(usize, Vec<T>)> = std::thread::scope(|scope| {
        let work = || {
            let mut mine = Vec::new();
            loop {
                let from = next.fetch_add(run, Ordering::Relaxed);
                if from >= n {
                    return mine;
                }
                mine.push((from, (from..(from + run).min(n)).map(&make).collect()));
            }
        };
        let threads: Vec<_> = (0..hands).map(|_| scope.spawn(work)).collect();
        threads.into_iter().flat_map(|t| t.join().expect("no worker panics")).collect()
    });
    done.sort_by_key(|(from, _)| *from);
    done.into_iter().flat_map(|(_, part)| part).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn everything_once_and_in_order() {
        for n in [0, 1, 7, 1000] {
            assert_eq!(super::spread(n, |i| i * 3), (0..n).map(|i| i * 3).collect::<Vec<_>>());
        }
    }
}
