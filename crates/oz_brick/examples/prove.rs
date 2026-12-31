//! Searches for machines that win each level with the parts unlocked by then.
//!   cargo run --release -p oz_brick --example prove [level ...]
use oz_brick::{
    catalog::{def, find},
    designs::*,
    levels,
    sim::{RATE, Sim},
};
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

fn candidates(level: u8) -> Vec<Design> {
    let have = |id: &str| def(find(id).unwrap()).unlock < levels::means(level);
    let mut out = Vec::new();
    let mut seed = 0x9E37_79B9_u32 ^ level as u32;
    let mut roll = |n: usize| { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed as usize % n };
    let wheels: Vec<(&'static str, i32)> = [("wheel_s", 1), ("wheel_m", 1), ("wheel_mw", 1), ("wheel_l", 2), ("wheel_lw", 2), ("wheel_xl", 3), ("spiked", 1), ("spiked_l", 2), ("slick", 1), ("balloon_tyre", 2), ("spiked_xl", 3), ("sticky_wheel", 1), ("star_wheel", 2)].into_iter().filter(|w| have(w.0)).collect();
    let motors: Vec<&'static str> = ["motor", "motor_big", "motor_fast"].into_iter().filter(|m| have(m)).collect();
    for _ in 0..400 {
        let (wheel, half) = wheels[roll(wheels.len())];
        let motor = motors[roll(motors.len())];
        let len = [6, 8, 10, 12, 16, 20, 24, 28, 32][roll(9)];
        let n = 2 + roll(4) as i32;
        let (a, z) = (half, len - 1 - half);
        let xs: Vec<i32> = (0..n).map(|i| a + (z - a) * i / (n - 1)).collect();
        let gap = (half * 2 + 1).max(if motor == "motor_big" { 2 } else { 1 });
        if xs.windows(2).any(|w| w[1] - w[0] < gap) || z <= a { continue; }
        let rear = roll(2) == 0;
        let w = if have("weight") { [0, 0, 2, 4][roll(4)] } else { 0 };
        let receiver = if rear { roll(3) as i32 } else { len - 2 - roll(3) as i32 };
        let weights = (0..w).map(|i| { let k = i / 2; if rear { k } else { len - 1 - k } }).collect();
        let draw = if motor == "motor_big" { 2.5 } else { 1.1 } * 2.0 * n as f32;
        let batteries = if have("battery") { ((draw - 4.0) / 6.0).ceil().clamp(0.0, 3.0) as i32 } else { 0 };
        out.push(Design::Rover(Rover { len, axles: xs.iter().map(|x| (*x, wheel, Some(motor))).collect(), receiver, weights, batteries }));
    }
    let wet = !levels::all()[level as usize - 1].water.is_empty();
    let mut extra = Vec::new();
    for weights in 0..3 { for long in [true, false] { extra.push(Design::Crawler { long, weights }); } }
    for wheel in ["wheel_m", "wheel_l", "spiked", "spiked_l", "wheel_lw", "wheel_xl", "balloon_tyre"] {
        for len in [12, 16, 20] {
            for foam in [true, false] { for propellers in 0..3 { if wet && have(wheel) { extra.push(Design::Boat { len, wheel, propellers, foam }); } } }
            extra.push(Design::Geared { len, wheel });
            extra.push(Design::Hooker { len, wheel });
        }
        for magnets in [1, 2, 3] { extra.push(Design::Magnetic { wheel, magnets }); }
    }
    extra.retain(|d| std::panic::catch_unwind(|| d.legal(level)).unwrap_or(false));
    let keep = out.len();
    for (i, e) in extra.into_iter().enumerate() { out.insert((i * 3).min(keep + i), e); }
    out
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let pick: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let jobs: Vec<usize> = if pick.is_empty() { (1..=levels::all().len()).collect() } else { pick };
    let next = AtomicUsize::new(0);
    let lines = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let Some(n) = jobs.get(next.fetch_add(1, Ordering::Relaxed)).copied() else { return };
                let level = &levels::all()[n - 1];
                let mut wins: Vec<(String, f32, usize, String)> = Vec::new();
                let mut best = (f32::MIN, String::new());
                let mut tried = 0;
                let start = std::time::Instant::now();
                'all: for d in candidates(n as u8) {
                    let Ok(b) = std::panic::catch_unwind(|| d.build(n as u8)) else { continue };
                    let (lo, hi) = b.bounds().unwrap();
                    if ((hi - lo + 1).as_vec3()).cmpgt(level.room).any() || !d.legal(n as u8) || wins.iter().any(|w| w.0 == d.name()) { continue; }
                    let styles: &[Style] = if level.movers.iter().any(|m| m.button.is_none()) { &[Style::Patient(0.5), Style::Patient(1.0)] } else { &[Style::Steady(1.0), Style::Steady(0.4)] };
                    for style in styles {
                        tried += 1;
                        let run = |aside: f32| {
                            let mut sim = Sim::new(level.clone());
                            let m = sim.add_machine(b.clone(), aside);
                            let (mut reach, mut since, mut fell) = (f32::MIN, 0, 0);
                            let patience = if matches!(style, Style::Patient(_)) { 15.0 } else { 3.0 };
                            for t in 0..((45.0 + level.length() * 0.25) * RATE) as usize {
                                sim.machines[m].pad = if t < 20 { Default::default() } else { d.pad(*style, &sim, m) };
                                sim.step();
                                sim.events.clear();
                                let x = sim.receiver_at(m).unwrap().x;
                                if sim.machines[m].rescues > fell { (fell, reach, since) = (sim.machines[m].rescues, x, t) }
                                if x > reach + 0.5 { reach = x; since = t; }
                                if sim.machines[m].finished.is_some() || sim.machines[m].fell || sim.machines[m].rescues > oz_brick::designs::LAPSES || (t - since) as f32 > patience * RATE { break; }
                            }
                            (reach, sim.machines[m].finished)
                        };
                        let (reach, won) = run(0.0);
                        if reach > best.0 { best = (reach, d.name()); }
                        // A long way leaves much to luck: it has to work from a little to the side too.
                        if n > levels::STORY && won.is_some() && run(0.3).1.is_none() { continue }
                        if let Some(t) = won {
                            wins.push((d.name(), t, b.parts.len(), format!("{style:?} {d:?}")));
                            if n > levels::STORY { eprintln!("{n} {} {t:.1}", d.name()) }
                            if wins.len() >= 4 { break 'all; }
                            break;
                        }
                    }
                    if start.elapsed().as_secs() > if n > levels::STORY { 900 } else { 25 } { break; }
                }
                let mut text = format!("{n:2} {:20} goal {:5.1} tried {tried:3} best {:6.1} ({})  par {} parts {}s\n", level.name, level.goal.lo.x, best.0, best.1, level.par_parts, level.par_time);
                for w in &wins { text += &format!("      WIN {:38} {:5.1}s {:3} parts  {}\n", w.0, w.1, w.2, w.3); }
                lines.lock().unwrap().push((n, text));
            });
        }
    });
    let mut lines = lines.into_inner().unwrap();
    lines.sort();
    for (_, l) in lines { print!("{l}"); }
}
