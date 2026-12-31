//! Every ready-made racer alone on every track: best lap, times put back. For tuning.
//! `cargo run -p oz_brick --example laps [racer] [track]`
use oz_brick::{levels::tracks, racers::*, sim::*};

fn main() {
    let pick: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let lines: Vec<String> = std::thread::scope(|s| {
        let all: Vec<_> = tracks::all().iter().enumerate().filter(|(i, _)| pick.get(1).is_none_or(|p| p == i)).map(|(_, l)| s.spawn(|| {
            let mut line = format!("{:22}", l.name);
            for (k, r) in ALL.iter().enumerate().filter(|(k, _)| pick.first().is_none_or(|p| p == k)) {
                let mut sim = Sim::new(l.clone());
                sim.open();
                sim.level.road.laps = 2;
                sim.enter(r.build(), k, 1);
                sim.machines[0].build.name.clear();
                let mut top = 0.0_f32;
                for t in 0..60 * 100 {
                    sim.machines[0].pad = if t < 20 { Default::default() } else { play(&sim, 0, 1.0) };
                    let was = sim.machines[0].rescues;
                    mind(&mut sim, 0);
                    if pick.len() > 1 && (t % 60 == 0 || sim.machines[0].rescues > was) { println!("{t:5} {:.0?} way {} speed {:.0}", sim.receiver_at(0).unwrap(), sim.contest.as_ref().unwrap().runners[0].way, sim.velocity(0).length()) }
                    sim.step();
                    top = top.max(sim.velocity(0).length());
                    if sim.machines[0].finished.is_some() { break }
                }
                let c = &sim.contest.as_ref().unwrap().runners[0];
                line += &format!(" | {:5.1} s {} back, top {top:3.0}{}", c.best, sim.machines[0].rescues, if sim.machines[0].finished.is_some() { ' ' } else { '!' });
            }
            line
        })).collect();
        all.into_iter().map(|h| h.join().unwrap()).collect()
    });
    println!("{:22} {}", "", ALL.iter().map(|r| format!(" | {:24}", r.name)).collect::<String>());
    for l in lines { println!("{l}") }
}
