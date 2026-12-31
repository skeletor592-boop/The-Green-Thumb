//! The promise: with only the parts the story has given you, every level can be won, and by
//! more than one kind of machine.

use oz_brick::{designs::*, levels, proven};
use std::collections::HashMap;

struct Win { time: f32, parts: usize, parts_used: Vec<&'static str> }

fn check(from: u8, to: u8) {
    let mut wins: HashMap<u8, Vec<Win>> = HashMap::new();
    for (n, design, style) in proven::all().into_iter().filter(|p| (from..=to).contains(&p.0)) {
        let level = &levels::all()[n as usize - 1];
        let build = design.build(n);
        for p in &build.parts {
            assert!(p.def().unlock < levels::means(n), "level {n}: {} uses {}, which is not unlocked yet", design.name(), p.def().id);
        }
        assert!(build.problems().iter().all(|p| !p.serious), "level {n}: {:?}", build.problems());
        let (lo, hi) = build.bounds().unwrap();
        assert!((hi - lo + 1).as_vec3().cmple(level.room).all(), "level {n}: too big to start");
        let out = attempt(level, &build, 45.0 + level.length() * if n as usize > levels::STORY { 0.25 } else { 0.0 }, |sim| design.pad(style, sim, 0));
        let time = out.time.unwrap_or_else(|| panic!("level {n} {}: {} got to {} of {}", level.name, design.name(), out.reach, level.goal.lo.x));
        let mut used: Vec<&str> = build.parts.iter().map(|p| p.def().id).collect();
        used.sort_unstable();
        used.dedup();
        wins.entry(n).or_default().push(Win { time, parts: build.parts.len(), parts_used: used });
    }
    for n in from..=to {
        let level = &levels::all()[n as usize - 1];
        let w = wins.get(&n).unwrap_or_else(|| panic!("nothing wins level {n}"));
        assert!(w.len() >= 2, "level {n} has one solution");
        assert!(w.iter().any(|a| w.iter().any(|b| a.parts_used != b.parts_used || a.parts != b.parts)), "level {n}: all winners are the same machine");
        assert!(w.iter().any(|w| w.parts <= level.par_parts), "level {n}: nobody earns the light star ({})", level.par_parts);
        assert!(w.iter().any(|w| w.time <= level.par_time), "level {n}: nobody earns the fast star ({})", level.par_time);
    }
}

macro_rules! places { ($($name:ident $from:literal $to:literal)*) => { $(#[test] fn $name() { check($from, $to); })* } }
places! { bedroom 1 5 kitchen 6 10 garage 11 15 living_room 16 20 mall 21 25 backyard 26 30 playground 31 35 workshop 36 40 bathroom 41 45 classroom 46 50 beach 51 55 winter 56 60 site 61 65 museum 66 70 party 71 75 attic 76 80 moon 81 85 lake 86 90 front_yard 91 95 floor 96 100
    house_tour 101 101 long_shift 102 102 shopping 103 103 garden 104 104 inspection 105 105 first_bell 106 106 ice_road 107 107 moonwalk 108 108 across_the_lake 109 109 grand_tour 110 110 }

/// A box with no wheels must not win anything.
#[test]
fn levels_are_not_won_by_sitting_there() {
    for level in levels::all() {
        let mut b = chassis("brick", 6, 1);
        b.add("receiver", [2, 1, 0], oz_brick::grid::Orient(0));
        assert_eq!(attempt(level, &b, 3.0, |_| Default::default()).time, None, "{}", level.name);
    }
}

/// The parts that are not wheels matter: machines using them win too.
#[test]
fn special_machines_work() {
    let t = |n: u8, d: Design, s: Style| attempt(&levels::all()[n as usize - 1], &d.build(40), 40.0, |sim| d.pad(s, sim, 0)).time;
    assert!(t(10, Design::Geared { len: 12, wheel: "wheel_l" }, Style::Steady(1.0)).is_some(), "geared climber");
    assert!(t(22, Design::Crawler { long: true, weights: 0 }, Style::Steady(1.0)).is_some(), "tracks");
    assert!(t(34, Design::Hooker { len: 12, wheel: "wheel_l" }, Style::Steady(1.0)).is_some(), "grapple");
    assert!(t(28, Design::Boat { len: 12, wheel: "wheel_m", propellers: 2, foam: true }, Style::Steady(1.0)).is_some(), "boat");
}
