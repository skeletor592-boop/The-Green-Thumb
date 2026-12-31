//! What was once wrong, and must not be again.

use glam::{IVec2, Vec2, Vec2Swizzles};
use hush::{
    data::{foes::Kind, perks::Perk, regions},
    sim::{
        Game, Input,
        foe::State,
        game::STEP,
        map::{Floor, Prop, Tile, toward},
        menu::Page,
        save::Save,
    },
};

fn game(floor: u16) -> Game {
    let mut save = Save::new("ONE", 0, 0, 5);
    save.level = regions::level(floor).round() as u32;
    save.mae_met = true;
    let mut game = Game::new(save);
    game.pages.clear();
    if floor > 0 {
        game.enter(floor);
    }
    game
}

fn wait(game: &mut Game, secs: f32) {
    for _ in 0..(secs / STEP) as u32 {
        game.step(&Input::default());
    }
}

/// Stands beside the first such thing there is and uses it.
fn uses(game: &mut Game, prop: impl Fn(Prop) -> bool) {
    let at = game.floor.props[game.floor.find(prop).expect("there is one")].at;
    let beside = [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].map(|way| at + way * 1.3).into_iter().find(|to| game.floor.tile_at(*to).walks() && game.floor.clear(at, *to, 0.3)).expect("room beside it");
    (game.body.at, game.body.yaw) = (beside, toward(at - beside));
    game.step(&Input { yaw: game.body.yaw, act: true, ..Input::default() });
}

#[test]
fn nobody_goes_past_a_guardian() {
    for region in 0..regions::COUNT {
        let mut game = game(regions::lords_floor(region));
        let lord = game.foes.iter().position(|f| f.kind.is_lord()).expect("a guardian");
        let bells = game.save.bells.len();
        // It is far off and has seen nobody: that is no way round it either.
        game.foes[lord].at = game.floor.start;
        let floor = game.floor.number;
        for way in [Prop::Heartbell, Prop::Down] {
            if game.floor.find(|p| p == way).is_some() {
                uses(&mut game, |p| p == way);
            }
        }
        assert_eq!((game.floor.number, game.save.bells.len()), (floor, bells), "region {region}");
    }
}

#[test]
fn a_guardians_gate_shuts_nobody_out() {
    for region in 0..regions::COUNT {
        let mut game = game(regions::lords_floor(region));
        game.join(Save::new("TWO", 0, 1, 9)).expect("a seat");
        let lord = game.foes.iter().position(|f| f.kind.is_lord()).expect("a guardian");
        let at = game.foes[lord].at;
        let Some((_, gate)) = game.floor.hall else { continue };
        // One is just outside the gate, seen through it; the other has not even set out.
        let paths = game.floor.distances(Floor::cell(at), Tile::walks);
        let near = |g: &Game, c: IVec2| g.floor.index(c).map_or(u16::MAX, |i| paths[i]);
        let outside = [IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y].map(|w| gate + w).into_iter().filter(|c| near(&game, *c) != u16::MAX).max_by_key(|c| near(&game, *c)).expect("a way in");
        game.body.at = Floor::middle(outside);
        game.others[0].body.at = game.floor.start;
        game.lord_wakes(lord);
        let inside = game.floor.distances(Floor::cell(at), Tile::walks);
        for (id, body, _) in game.bodies() {
            assert_ne!(inside[game.floor.index(Floor::cell(body.at)).expect("on the floor")], u16::MAX, "region {region}: {id} is shut out");
        }
    }
}

#[test]
fn one_who_yields_does_so_once_and_waits() {
    let floor = (0..regions::COUNT).map(regions::lords_floor).find(|f| game(*f).foes.iter().any(|f| f.kind == Kind::Mae)).expect("she is somewhere");
    let mut game = game(floor);
    let i = game.foes.iter().position(|f| f.kind == Kind::Mae).expect("she is here");
    game.foes[i].wake();
    game.foes[i].burn = 9.0;
    let level = game.save.level;
    for _ in 0..3 {
        game.foe_dies(i, false, false);
    }
    assert!(game.foes[i].yields() && game.foes[i].burn == 0.0);
    // Whoever loses the page is asked again.
    game.pages.clear();
    wait(&mut game, 0.5);
    assert_eq!(game.pages.iter().filter(|p| p.page == Page::MaeChoice).count(), 1);
    game.pages.clear();
    game.end_mae(true);
    let after = (game.save.level, game.save.points);
    game.end_mae(false);
    assert!(game.save.mae_spared && (game.save.level, game.save.points) == after && after.0 >= level);
}

#[test]
fn nothing_strikes_through_a_wall() {
    let mut game = game(1);
    game.foes.clear();
    let at = game.floor.start;
    let way = [IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y].into_iter().find(|w| (1..=2).all(|k| game.floor.tile(Floor::cell(at) + *w * k).walks())).expect("room");
    game.body.at = Floor::middle(Floor::cell(at));
    let id = game.add_foe(Kind::Ghoul, Floor::middle(Floor::cell(at) + way * 2), 1.0);
    // It is close enough, but for what stands between.
    game.floor.set(Floor::cell(at) + way, Tile::Rock);
    for y in -1..=1 {
        for x in -1..=1 {
            let side = Floor::cell(at) + way + IVec2::new(x, y) * way.yx().abs();
            game.floor.set(side, Tile::Rock);
        }
    }
    let i = game.foes.iter().position(|f| f.id == id).expect("just put there");
    let mut mv = game.foes[i].kind.moves(0)[0];
    mv.reach = 6.0;
    game.foes[i].wake();
    game.foes[i].yaw = toward(-way.as_vec2());
    let life = game.body.life;
    game.begin_blow(i, mv);
    while matches!(game.foes[i].state, State::Wind { .. }) {
        game.step(&Input::default());
    }
    assert!(game.body.life >= life, "it was hit through rock");
}

#[test]
fn a_second_wind_is_there_for_fire_too() {
    let mut game = game(1);
    game.foes.clear();
    game.sum.add(&[(Perk::SecondWind, 1)]);
    game.save.second_wind = true;
    (game.body.life, game.body.burning) = (0.2, 3.0);
    wait(&mut game, 0.5);
    assert!(game.dying.is_none() && !game.save.second_wind && game.body.life > 0.0);
}

#[test]
fn a_halo_burns_what_stands_close() {
    let mut game = game(1);
    game.foes.clear();
    game.sum.add(&[(Perk::Halo, 1)]);
    (game.save.lamp, game.save.oil) = (true, 1.0);
    let id = game.add_foe(Kind::Ghoul, game.body.at + Vec2::new(0.9, 0.0), 1.0);
    game.foes[0].wake();
    let life = game.foes[0].life;
    wait(&mut game, 1.0);
    assert!(game.foes.iter().find(|f| f.id == id).is_none_or(|f| f.life < life));
}

#[test]
fn a_mirror_that_kills_leaves_it_dead() {
    let mut game = game(1);
    game.foes.clear();
    let id = game.add_foe(Kind::Ghoul, game.body.at + Vec2::new(1.2, 0.0), 1.0);
    game.foes[0].wake();
    game.foe_dies(0, false, false);
    game.foe_shaken(0);
    assert!(matches!(game.foes[0].state, State::Dead { .. }) && game.foes[0].id == id);
}

#[test]
fn what_was_asked_of_somebody_is_not_paid_for_twice() {
    let mut game = game(0);
    let who = hush::data::story::Who::Rook;
    game.free(who);
    let (gold, level, lesson, points) = (game.save.gold, game.save.level, game.save.lesson, game.save.points);
    game.free(who);
    assert_eq!((gold, level, lesson, points), (game.save.gold, game.save.level, game.save.lesson, game.save.points));
}

#[test]
fn a_thing_nobody_knows_does_not_cost_the_rest() {
    let dir = std::env::temp_dir().join(format!("hush-mended-{}", std::process::id()));
    let mut save = Save::new("ONE", 0, 0, 5);
    let many = save.pack.len();
    save.gain(hush::data::gear::What::Charm(250), 0, Vec::new(), None);
    save.write(&dir, 0).expect("it can be written");
    let back = Save::read(&dir, 0);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(back.expect("it can be read").pack.len(), many);
}

/// A guardian's hall takes fire while it gets up, all of it, whether one looks on or not.
#[test]
fn the_bowls_in_a_hall_are_lit_as_its_guardian_gets_up() {
    let lit = |hurry: bool| {
        let mut game = Game::new(Save::new("BOT", 0, 0, 5));
        game.pages.clear();
        game.enter(3);
        let i = game.foes.iter().position(|f| f.kind.is_lord()).expect("it is on its floor");
        let bowls = |g: &Game, used: bool| g.floor.props.iter().filter(|p| p.prop == Prop::Brazier && p.used == used).count();
        assert!(bowls(&game, false) >= 6 && bowls(&game, true) == 0);
        game.body.at = game.foes[i].at + Vec2::new(0.0, 6.0);
        game.make_entrance(i);
        let mut secs = 0.0;
        while matches!(game.lord_shows(), Some((_, hush::sim::foe::Act::Entrance, ..))) && secs < 20.0 {
            if hurry && secs > hush::data::lords::HEARD_OUT + 0.1 {
                game.hurry_on();
            }
            let ask = Input { yaw: game.body.yaw, ..Input::default() };
            game.step(&ask);
            secs += STEP;
        }
        assert_eq!(bowls(&game, false), 0);
        secs
    };
    assert!(lit(true) + 3.0 < lit(false), "nobody could get on with it");
}
