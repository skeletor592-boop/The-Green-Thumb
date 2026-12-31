//! What finding things does for somebody on the way down: enough to be glad of, and not so
//! much that the deep is no deeper than the first floor.

use hush::data::{perks::Perk, regions};
use hush::sim::save::{Save, usual_life};
use oz_core::rng::Rng;

/// Things one comes by on a floor: chests, what foes drop, what is for sale.
const FOUND_ON_A_FLOOR: usize = 9;
const SEEDS: u64 = 12;

struct Dressed {
    /// Of what is usual at that level with nothing on.
    life: f32,
    armour: f32,
    might: f32,
}

fn dressed_by(floor: u16) -> Dressed {
    let mut all = Dressed { life: 0.0, armour: 0.0, might: 0.0 };
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed * 31 + 7);
        let mut save = Save::new("A", 0, (seed % 12) as u8, seed);
        for at in 1..=floor {
            save.level = regions::level(at).round() as u32;
            for _ in 0..FOUND_ON_A_FLOOR {
                let (what, tier, traits, named) = save.roll(&mut rng, at, 0);
                save.gain(what, tier, traits, named);
            }
            save.dress_well(None);
        }
        let sum = save.sum();
        all.life += save.max_life(&sum) / usual_life(save.level as f32) / SEEDS as f32;
        all.armour += sum.get(Perk::Armour) as f32 / SEEDS as f32;
        all.might += sum.get(Perk::Might) as f32 / SEEDS as f32;
    }
    all
}

#[test]
fn what_is_found_helps_and_does_not_do_all_of_it() {
    for floor in [1, 3, 6, 9, 12, 15, 18, 21, 24, 27] {
        let d = dressed_by(floor);
        println!("floor {floor:2}: life x{:.2}, armour {:.0}%, might +{:.0}%", d.life, d.armour, d.might);
        assert!((1.1..1.5).contains(&d.life) && d.armour < 35.0 && d.might < 25.0, "floor {floor} is not balanced for that");
    }
}
