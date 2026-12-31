//! Lets the ready-made robots fight each other, to see that no weapon is useless or unfair.
//!   cargo run --release -p oz_brick --example arena [arena ...]
use oz_brick::{fighters::*, levels::arenas, sim::Out};
use std::sync::Mutex;

fn main() {
    let pick: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    for f in &ALL { let b = f.build(); println!("{:8} {} parts, {:?}", f.name, b.parts.len(), b.problems()); }
    let jobs: Vec<(usize, usize, usize)> = (if pick.is_empty() { vec![0] } else { pick }).into_iter().flat_map(|a| (0..ALL.len()).flat_map(move |i| (i + 1..ALL.len()).map(move |j| (a, i, j)))).collect();
    let (next, lines) = (Mutex::new(jobs.into_iter()), Mutex::new(Vec::new()));
    let wins = Mutex::new(vec![(0, 0.0_f32); ALL.len()]);
    std::thread::scope(|s| for _ in 0..4 {
        s.spawn(|| loop {
            let Some((a, i, j)) = next.lock().unwrap().next() else { return };
            let sim = duel(&arenas::all()[a], &[i, j], 90.0);
            let m = |k: usize| { let m = &sim.machines[k]; format!("dealt {:5.0} left {:3.0}% off {:2} {:?}", m.wounds.dealt, sim.health(k) * 100.0, m.wounds.broken.iter().filter(|b| **b).count(), m.wounds.out.map(|o: (f32, Out)| o.1)) };
            let best = sim.ending().map_or_else(|| (sim.health(1) > sim.health(0)) as usize, |e| e.winner.unwrap_or(0));
            let mut w = wins.lock().unwrap();
            w[[i, j][best]].0 += 1;
            for (k, f) in [i, j].into_iter().enumerate() { w[f].1 += sim.machines[k].wounds.dealt }
            lines.lock().unwrap().push(format!("{a:2} {:8} v {:8} {:5.1}s {} | {} | finite {}", ALL[i].name, ALL[j].name, sim.time, m(0), m(1), sim.is_finite()));
        });
    });
    let mut lines = lines.into_inner().unwrap();
    lines.sort();
    for l in lines { println!("{l}") }
    for (f, w) in ALL.iter().zip(wins.into_inner().unwrap()) { println!("{:8} wins {} dealt {:.0}", f.name, w.0, w.1) }
}
