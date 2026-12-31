//! Drives every answer to every puzzle and says how it went. With a number, that puzzle only and
//! where the machine is every half second.
//! `cargo run -p oz_brick --example puzzles [puzzle, from 0]`
use oz_brick::{levels::puzzles, sim::{RATE, Sim}};

fn main() {
    let pick: Option<usize> = std::env::args().nth(1).and_then(|a| a.parse().ok());
    for a in puzzles::answers().iter().filter(|a| pick.is_none_or(|p| p == a.puzzle)) {
        let l = &puzzles::all()[a.puzzle];
        let Ok(b) = std::panic::catch_unwind(a.build) else { continue };
        for p in b.problems() { println!("  ! {}", p.text) }
        let mut sim = Sim::new(l.clone());
        sim.add_machine(b.clone(), 0.0);
        for t in 0..(60.0 * RATE) as usize {
            if t >= 20 { sim.machines[0].pad = (a.drive)(&sim, 0) }
            sim.step();
            if pick.is_some() { for e in &sim.events { if let oz_brick::sim::Event::Shot { from, to, hit } = e { println!("      shot {from:.1} to {to:.1} {hit}") } } }
            sim.events.clear();
            if pick.is_some() && t % 12 == 0 {
                let p = sim.body_poses(0).next().unwrap();
                println!("{:5.1} at {:.1} nose {:.1} up {:.2} on {:?} props {:.1?}", sim.time, sim.receiver_at(0).unwrap_or_default(), p.rot * glam::Vec3::X, (p.rot * glam::Vec3::Y).y, sim.pressed, sim.prop_poses().map(|p| p.at).collect::<Vec<_>>());
            }
            if sim.machines[0].finished.is_some() || sim.machines[0].fell { break }
        }
        println!("{:24} {:16} {:3} parts {:?} at {:.1}{}", l.name, a.name, b.parts.len(), sim.machines[0].finished, sim.receiver_at(0).unwrap_or_default(), if sim.machines[0].fell { " fell" } else { "" });
    }
}
