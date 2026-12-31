//! Bots only shoot at what they could really see. Every mode (and every horde map) is played
//! by bots, and each round they fire is checked: is there an enemy along the gun with nothing
//! solid - wall, terrain, cliff, shut door - in between? Now and then firing back at a sound or
//! at where someone just ducked is fair; hosing a wall because someone is behind it is not.
//!
//! `SIGHT_SECONDS=300 MODES=horde cargo test --release -p iron_town --test bot_sight --
//! --nocapture` plays longer, and only the modes named.

use bevy::{ecs::message::Messages, prelude::*, state::app::StatesPlugin, time::TimeUpdateStrategy};
use iron_town::IronTownPlugin;
use oz_core::worldgen::{Layout, WorldRecipe};
use oz_sim::{breakables, combat::Solid, enemy::Enemy, prelude::*, zombies::DoorBlock};
use std::{collections::HashMap, time::Duration};

const FRAME: f32 = 1.0 / 30.0;

#[derive(Default)]
struct Tally {
    shots: u32,
    /// Fired with no enemy in the open anywhere near the line of the gun.
    blind: u32,
    /// Of those, with an enemy along that line behind something: shot at through a wall.
    walled: u32,
    round: u16,
    kills: u32,
}

/// Bots alone for `seconds`, counting their shots.
fn play(mut rules: Rules, seconds: f32) -> Tally {
    let horde = rules.horde;
    rules.score_limit = 0;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, SimPlugin, IronTownPlugin));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(FRAME)));
    let mut setup = MatchSetup::offline(rules, "SIGHT");
    if horde {
        setup.carry = Some(Carry { observing: true, ..Default::default() });
    } else {
        setup.local_player = None;
    }
    app.world_mut().resource_mut::<PendingMatch>().0 = Some(setup);
    for _ in 0..20 {
        app.update();
    }
    app.world_mut().write_message(CommandEvent { player: 0, command: PlayerCommand::Lobby(LobbyAction::Start) });
    for _ in 0..(6.5 / FRAME) as usize {
        app.update();
    }
    let map = app.world().resource::<Map>().0.clone();
    let statics = app.world().resource::<Statics>().0.clone();
    let mut cursor = app.world().resource::<Messages<FxEvent>>().get_cursor();
    let mut out = Tally::default();
    let mut elapsed = 0.0;
    while elapsed < seconds {
        // Where everyone stood as the bots pulled the trigger (whoever they hit may be gone after).
        let world = app.world_mut();
        let foes: Vec<(u8, Vec3, u8)> = world.query::<(&Player, &Transform, &PlayerInput)>().iter(world).map(|(p, t, i)| (p.team, t.translation, i.stance)).collect();
        let husks: Vec<[Vec3; 3]> = world.query::<(&Transform, &Enemy)>().iter(world).map(|(t, e)| oz_sim::zombies::body_spheres(e, t).map(|s| s.0)).collect();
        app.update();
        elapsed += FRAME;
        // One for each pull of a trigger: a shotgun's ten pellets are one decision, not ten.
        let shots: std::collections::BTreeSet<u8> = {
            let events = app.world().resource::<Messages<FxEvent>>();
            cursor
                .read(events)
                .filter_map(|e| match e {
                    FxEvent::Shot { by, .. } => Some(*by),
                    _ => None,
                })
                .collect()
        };
        let state = app.world().resource::<MatchState>();
        out.round = state.horde.round;
        out.kills = if horde { state.horde.kills } else { state.roster.iter().map(|r| r.kills as u32).sum() };
        if horde && state.over() {
            break;
        }
        if !horde && state.phase == Phase::Won {
            app.world_mut().resource_mut::<MatchState>().phase = Phase::Live;
        }
        if shots.is_empty() {
            continue;
        }
        let world = app.world_mut();
        let bots: HashMap<u8, (u8, Vec3, PlayerInput)> =
            world.query_filtered::<(&Player, &Transform, &PlayerInput), With<Bot>>().iter(world).map(|(p, t, i)| (p.id, (p.team, t.translation, *i))).collect();
        let boxes: Vec<oz_core::collide::Aabb> = world
            .query_filtered::<(&Transform, &Solid), Or<(With<breakables::Door>, With<breakables::ClutterPiece>, With<Structure>, With<DoorBlock>)>>()
            .iter(world)
            .map(|(t, s)| s.aabb(t))
            .collect();
        for by in shots {
            let Some((team, feet, input)) = bots.get(&by) else { continue };
            let eye = oz_sim::player::shot_origin(&statics, *feet, input);
            let aim = input.aim_dir();
            let targets: Vec<Vec<Vec3>> = if horde {
                husks.iter().map(|h| h.to_vec()).collect()
            } else {
                foes.iter().filter(|f| f.0 != *team).map(|f| [0.2, 0.5, 0.75, 0.95].map(|up| f.1 + Vec3::Y * stance::height(f.2) * up).to_vec()).collect()
            };
            let (mut seen, mut behind) = (false, false);
            for body in targets {
                for at in body {
                    let to = at - eye;
                    let d = to.length().max(1e-3);
                    let dir = to / d;
                    // Within a couple of metres of the line at that range, or 12 degrees.
                    if dir.dot(aim) < 0.978 && (dir - aim).length() * d > 1.5 {
                        continue;
                    }
                    behind = true;
                    let wall = statics.raycast(eye, dir, d).is_some_and(|(hit, _)| hit < d - 0.05)
                        || map.raycast(eye, dir, d) < d - 0.4
                        || boxes.iter().any(|b| b.ray(eye, dir, d - 0.05).is_some());
                    if !wall {
                        seen = true;
                        break;
                    }
                }
                if seen {
                    break;
                }
            }
            if !seen && behind && std::env::var_os("SIGHT_DEBUG").is_some() {
                let near = husks.iter().map(|h| h[1].distance(eye)).fold(f32::MAX, f32::min);
                println!("{elapsed:.2} bot {by} at {eye:.2} along {aim:.2}; nearest husk {near:.1} m");
            }
            out.shots += 1;
            out.blind += u32::from(!seen);
            out.walled += u32::from(!seen && behind);
        }
    }
    out
}

fn wanted(name: &str) -> bool {
    std::env::var("MODES").map_or(true, |o| o.split(',').any(|m| m == name))
}

fn seconds(default: f32) -> f32 {
    std::env::var("SIGHT_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

/// Prints how a run went; returns what was wrong with it, if anything.
fn check(name: &str, t: &Tally, limit: f32) -> Option<String> {
    let pct = |n: u32| 100.0 * n as f32 / t.shots.max(1) as f32;
    println!("{name}: {} shots, {:.1}% blind, {:.1}% at someone behind a wall; round {}, {} kills", t.shots, pct(t.blind), pct(t.walled), t.round, t.kills);
    if t.shots <= 20 {
        return Some(format!("{name}: the bots hardly fought"));
    }
    (pct(t.walled) >= limit).then(|| format!("{name}: {:.1}% of the bots' shots went at someone behind something solid", pct(t.walled)))
}

#[test]
fn horde_bots_only_shoot_husks_they_can_see() {
    if !wanted("horde") {
        return;
    }
    std::thread::scope(|s| {
        let runs: Vec<_> = Layout::HORDE
            .into_iter()
            .map(|layout| {
                s.spawn(move || {
                    let mut rules = iron_town::horde_rules(7);
                    rules.recipe = WorldRecipe::horde(layout);
                    rules.team_size = 4;
                    (layout, play(rules, seconds(240.0)))
                })
            })
            .collect();
        let mut faults = Vec::new();
        for run in runs {
            let (layout, tally) = run.join().unwrap();
            faults.extend(check(layout.title(), &tally, 3.0));
        }
        assert!(faults.is_empty(), "{faults:?}");
    });
}

#[test]
fn versus_bots_only_shoot_enemies_they_can_see() {
    let mut runs = vec![("tdm", iron_town::deathmatch_rules(4)), ("scavenge", iron_town::scavenge_rules(5)), ("domination", iron_town::domination_rules(5)), ("search", iron_town::search_rules(9)), ("hunt", iron_town::hunt_rules(9)), ("extraction", iron_town::extraction_rules(3))];
    let mut hills = iron_town::deathmatch_rules(4);
    hills.recipe = WorldRecipe::preset(Layout::Mountainside, hills.recipe.biome, hills.recipe.weather);
    runs.push(("mountain", hills));
    std::thread::scope(|s| {
        let runs: Vec<_> = runs.into_iter().filter(|(name, _)| wanted(name)).map(|(name, rules)| s.spawn(move || (name, play(rules, seconds(150.0))))).collect();
        let mut faults = Vec::new();
        for run in runs {
            let (name, tally) = run.join().unwrap();
            faults.extend(check(name, &tally, 8.0));
        }
        assert!(faults.is_empty(), "{faults:?}");
    });
}
