//! A bot on every way there is.


use ledge::{
    race::{LEVELS, spec},
    runner::{Bot, Fx, Runner},
    way::{Spec, Way, lay},
};

fn run(way: &Way, seed: u64) -> (Option<f32>, Runner, Vec<u16>) {
    let (mut me, mut bot) = (Runner::new(way, 0), Bot::new(seed));
    let (mut t, dt) = (0.0f32, 1.0 / 60.0);
    let mut fell = Vec::new();
    while t < way.length / 3.0 + 60.0 && me.done.is_none() {
        t += dt;
        let hands = bot.hands(&me, way, t);
        for fx in me.step(&hands, way, t, dt) {
            if fx == Fx::Fall {
                fell.push(me.last);
            }
        }
        assert!(me.at.is_finite());
    }
    (me.done, me, fell)
}

#[test]
fn the_bot_gets_to_work_on_every_way() {
    let mut bad = 0;
    for n in 0..LEVELS {
        let way = lay(spec(n, 0));
        let (done, me, fell) = run(&way, 3);
        println!("{n:2} {:4.0} m {:3} roofs: {} s, {:.1} m/s, {} falls {:?}, {} last steps, row {}", way.length, way.roofs.len(), done.map_or("NEVER".into(), |d| format!("{d:.1}")), way.length / done.unwrap_or(999.0), me.falls, fell.iter().map(|f| (*f, &way.roofs[*f as usize].things, way.roofs[*f as usize].kind, me.at)).collect::<Vec<_>>().iter().take(3).collect::<Vec<_>>(), me.lasts, me.best);
        bad += (done.is_none() || me.falls > 4) as u32;
    }
    assert_eq!(bad, 0);
}

#[test]
fn and_on_fifty_others() {
    let (mut falls, mut roofs) = (0, 0);
    for seed in 0..50u64 {
        let way = lay(Spec { seed: seed * 991 + 5, from: (seed % 6) as u8, count: 1 + (seed % 3) as u8, length: 420.0, hard: (seed % 7) as f32 / 6.0 });
        let (done, me, fell) = run(&way, seed);
        assert!(done.is_some(), "seed {seed}: stuck at {} of {}, {:?}", me.last, way.roofs.len(), fell);
        falls += me.falls;
        roofs += way.roofs.len();
    }
    println!("{falls} falls on {roofs} roofs");
    assert!(falls * 25 < roofs as u32);
}
