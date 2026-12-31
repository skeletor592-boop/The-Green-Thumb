//! A balance bench, not a test of rules: thousands of one-against-one fights on an empty floor,
//! with the game's own weapons, recoil, parts, perks and movement, between two fighters who aim
//! about as people do (reaction time, a hand that is never quite still, sights that take a
//! moment to come up). It prints who wins with what at which distance. Run before and after
//! changing weapons, parts, perks or gear:
//!
//! `DUEL=guns cargo test --release -p iron_town --test duel_lab -- --ignored --nocapture`
//!
//! `DUEL` is `guns` (every gun as it comes, against every other), `launchers`, `styles` (how each
//! gun is best held), `check` (how good the fighters are), `parts` (every attachment and
//! ammunition on every gun, against the same gun without), `builds` (picks the best parts for each
//! gun, then every build against every other), `perks`, `gear` or `loadouts`. `DUEL_N` is the
//! number of fights for each question, `DUEL_SKILL` how unsteady the hands are (1 = a good
//! player, 1.8 = an ordinary one).
use bevy::{prelude::*, state::app::StatesPlugin, time::TimeUpdateStrategy};
use iron_town::{IronTownPlugin, deathmatch_rules};
use oz_core::{
    arsenal::{Action, FireMode, GunClass, SLOT_COUNT, options},
    collide::{Aabb, StaticWorld},
    content::{GearKind, PerkEffect},
    kit::gun,
    rng::Rng,
};
use oz_sim::{
    net::NetIds,
    player::{AimRecoil, LocalPlayer, Loadout, apply_loadout, buttons, tuned},
    prelude::*,
    session::player_bundle,
};
use std::{
    collections::VecDeque,
    f32::consts::TAU,
    sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}},
    time::Duration,
};

const DT: f32 = 1.0 / 60.0;
const LANES: usize = 12;
const LANE_WIDTH: f32 = 22.0;
/// The floor hangs high over a town nobody sees.
const FLOOR: f32 = 120.0;
/// Fights are at these distances (m), and this often in a match on foot.
const RANGES: [(f32, f32); 5] = [(4.0, 0.20), (10.0, 0.30), (20.0, 0.25), (35.0, 0.15), (60.0, 0.10)];
/// Nobody down after this long: a draw.
const LIMIT: f32 = 12.0;
/// How long the hand takes to follow the eye, in seconds.
const SLOW: f32 = 0.085;
/// The perk of somebody who has none that matters here (Free Runner: ladders).
const NO_PERK: u8 = 14;
/// Smoke, which nobody here throws.
const NO_GEAR: u8 = 2;
const HEAD: f32 = 1.62;
const CHEST: f32 = 1.2;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Build {
    gun: usize,
    parts: [u8; SLOT_COUNT],
    perk: u8,
    gear: u8,
    /// Aims at the head, not the chest.
    head: bool,
    /// Fires from the hip.
    hip: bool,
}

impl Build {
    fn plain(catalog: &Catalog, gun: usize) -> Self {
        Self { gun, parts: catalog.weapons[gun].defaults, perk: NO_PERK, gear: NO_GEAR, head: false, hip: false }
    }

    fn style(mut self, style: usize) -> Self {
        (self.head, self.hip) = (style & 1 != 0, style & 2 != 0);
        self
    }
}

/// One question: how does `a` do against `b` at this distance?
#[derive(Clone, Copy)]
struct Question {
    a: Build,
    b: Build,
    range: f32,
    fights: usize,
}

#[derive(Clone, Copy, Default, Debug)]
struct Answer {
    /// Of the fights, `a` won this many (a draw counts half).
    wins: f32,
    fights: f32,
    /// Seconds the fights that `a` won took.
    seconds: f32,
    clean: f32,
    /// Shots `a` fired with the gun in question, and health they took off.
    shots: f32,
    hurt: f32,
}

impl Answer {
    fn rate(&self) -> f32 {
        self.wins / self.fights.max(1.0)
    }
}

/// Somebody's eyes and hands.
struct Hands {
    recoil: AimRecoil,
    reaction: f32,
    noise: Vec2,
    /// Where the other one was, lately.
    seen: VecDeque<Vec3>,
    strafe: f32,
    turn: f32,
    /// How well this one leads a moving target (1 is exactly).
    lead: f32,
    /// How far the sights are up (as `oz_client` brings them up).
    ads: f32,
    click: f32,
    gear: bool,
    gear_wait: f32,
    pistol: bool,
}

struct Lane {
    fight: Option<(usize, f32)>,
    /// The first one's shot counter at the start.
    shots: u32,
    who: [Entity; 2],
    hands: [Hands; 2],
}

fn fresh(rng: &mut Rng, foe: Vec3) -> Hands {
    Hands {
        recoil: AimRecoil::default(),
        reaction: rng.range(0.20, 0.32),
        noise: Vec2::ZERO,
        seen: VecDeque::from(vec![foe; 9]),
        strafe: if rng.chance(0.5) { 1.0 } else { -1.0 },
        turn: rng.range(0.2, 0.8),
        lead: rng.range(0.75, 1.15),
        ads: 0.0,
        click: 0.0,
        gear: false,
        gear_wait: 0.0,
        pistol: false,
    }
}

fn skill() -> f32 {
    std::env::var("DUEL_SKILL").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0)
}

fn arena() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, SimPlugin, IronTownPlugin));
    app.edit_schedule(Update, |s| {
        s.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
    });
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)));
    let mut rules = deathmatch_rules(7);
    (rules.no_bots, rules.team_revives, rules.score_limit, rules.respawn_seconds) = (true, false, 0, 1.0e6);
    app.world_mut().resource_mut::<PendingMatch>().0 = Some(MatchSetup::offline(rules, "BENCH"));
    for _ in 0..30 {
        app.update();
    }
    app.world_mut().write_message(CommandEvent { player: 0, command: PlayerCommand::Lobby(LobbyAction::Start) });
    for _ in 0..(7.0 / DT) as usize {
        app.update();
    }
    assert_eq!(app.world().resource::<MatchState>().phase, Phase::Live);
    let half = app.world().resource::<Map>().recipe.half_extent;
    let mut floor = StaticWorld::new(half);
    floor.add(Aabb::new(Vec3::new(0.0, FLOOR - 1.0, 0.0), Vec3::new(half, 1.0, half)));
    app.world_mut().resource_mut::<Statics>().0 = Arc::new(floor);
    app
}

/// Works through the questions, a dozen fights at a time on every core.
fn ask(questions: &[Question]) -> Vec<Answer> {
    let answers = Mutex::new(vec![Answer::default(); questions.len()]);
    let jobs: Vec<usize> = questions.iter().enumerate().flat_map(|(i, q)| std::iter::repeat_n(i, q.fights)).collect();
    let next = AtomicUsize::new(0);
    let threads = std::env::var("DUEL_THREADS").ok().and_then(|n| n.parse().ok()).unwrap_or(4usize);
    std::thread::scope(|s| {
        for t in 0..threads {
            let (answers, jobs, next) = (&answers, &jobs, &next);
            s.spawn(move || fight(questions, jobs, next, answers, 1 + t as u64));
        }
    });
    answers.into_inner().unwrap()
}

fn fight(questions: &[Question], jobs: &[usize], next: &AtomicUsize, answers: &Mutex<Vec<Answer>>, seed: u64) {
    let mut app = arena();
    let mut rng = Rng::new(seed * 7919);
    let unsteady = skill();
    let mut lanes: Vec<Lane> = (0..LANES)
        .map(|lane| {
            let who = [0u8, 1].map(|side| {
                let id = 60 + (lane * 2) as u8 + side;
                let world = app.world_mut();
                let bundle = player_bundle(world.resource::<Content>(), world.resource::<Rules>(), world.resource::<Map>(), id, format!("D{id}"), side);
                let net = world.resource_mut::<NetIds>().next();
                world.spawn((bundle, LocalPlayer, net)).id()
            });
            Lane { fight: None, shots: 0, who, hands: [fresh(&mut rng, Vec3::ZERO), fresh(&mut rng, Vec3::ZERO)] }
        })
        .collect();
    let mut mine = vec![Answer::default(); questions.len()];
    let mut running = 0;
    let mut dry = false;
    loop {
        for (n, lane) in lanes.iter_mut().enumerate() {
            // Is it decided?
            if let Some((job, spent)) = &mut lane.fight {
                *spent += DT;
                let hp = lane.who.map(|e| app.world().get::<Health>(e).unwrap().hp);
                let (dead_a, dead_b) = (hp[0] <= 0.0, hp[1] <= 0.0);
                if dead_a || dead_b || *spent > LIMIT {
                    let answer = &mut mine[*job];
                    answer.fights += 1.0;
                    answer.shots += app.world().get::<Arsenal>(lane.who[0]).unwrap().shots.wrapping_sub(lane.shots) as f32;
                    answer.hurt += 100.0 - hp[1].max(0.0);
                    if dead_a == dead_b {
                        answer.wins += 0.5;
                    } else if dead_b {
                        answer.wins += 1.0;
                        answer.seconds += *spent;
                        answer.clean += 1.0;
                    }
                    lane.fight = None;
                    running -= 1;
                }
            }
            if lane.fight.is_none() && !dry {
                let at = next.fetch_add(1, Ordering::Relaxed);
                let Some(&job) = jobs.get(at) else {
                    dry = true;
                    continue;
                };
                let q = questions[job];
                let x = (n as f32 - (LANES - 1) as f32 * 0.5) * LANE_WIDTH;
                // (Who stands at which end changes, in case it matters.)
                let end = if rng.chance(0.5) { 0.5 } else { -0.5 };
                let spots = [Vec3::new(x, FLOOR, q.range * end), Vec3::new(x, FLOOR, -q.range * end)];
                for side in 0..2 {
                    ready(&mut app, lane.who[side], [q.a, q.b][side], spots[side], spots[1 - side], &mut rng);
                    lane.hands[side] = fresh(&mut rng, spots[1 - side]);
                }
                lane.fight = Some((job, 0.0));
                lane.shots = app.world().get::<Arsenal>(lane.who[0]).unwrap().shots;
                running += 1;
            } else if let Some((job, _)) = lane.fight {
                let q = questions[job];
                for side in 0..2 {
                    act(&mut app, lane.who[side], lane.who[1 - side], [q.a, q.b][side], &mut lane.hands[side], &mut rng, unsteady);
                }
            }
        }
        if running == 0 && dry {
            break;
        }
        app.update();
    }
    let mut all = answers.lock().unwrap();
    for (sum, new) in all.iter_mut().zip(mine) {
        sum.wins += new.wins;
        sum.fights += new.fights;
        sum.seconds += new.seconds;
        sum.clean += new.clean;
        sum.shots += new.shots;
        sum.hurt += new.hurt;
    }
}

/// Puts somebody down whole with this build, looking roughly the right way.
fn ready(app: &mut App, who: Entity, build: Build, at: Vec3, foe: Vec3, rng: &mut Rng) {
    let world = app.world_mut();
    let catalog = world.resource::<Content>().0.clone();
    let id = world.get::<Player>(who).unwrap().id;
    world.resource_mut::<MatchState>().downed.retain(|d| d.player != id);
    // Whatever is still in the air belongs to the last fight.
    let old: Vec<Entity> = world.query::<(Entity, &oz_sim::combat::Projectile)>().iter(world).filter(|(_, p)| p.owner == Some(id)).map(|(e, _)| e).collect();
    for shot in old {
        world.despawn(shot);
    }
    let mut arsenal = world.get_mut::<Arsenal>(who).unwrap().clone();
    let mut player = world.get::<Player>(who).unwrap().clone();
    (player.respawn, player.lost, player.limb_hp, player.burn, player.burn_time, player.down_used) = (0.0, 0, [oz_sim::player::LIMB_HP; 4], 0.0, 0.0, false);
    (player.protect, player.calm, player.cooking, player.melee, player.gear_latch, player.streak) = (0.0, 0.0, None, 0.0, false, 0);
    let second = gun::PISTOL;
    let tube = catalog.weapons[build.gun].class.secondary();
    let (primary, other) = if tube { (gun::CARBINE, build.gun) } else { (build.gun, second) };
    let parts = if tube { [catalog.weapons[primary].defaults, build.parts] } else { [build.parts, catalog.weapons[second].defaults] };
    for weapon in &mut arsenal.weapons {
        weapon.reserve = 0;
    }
    apply_loadout(&catalog, &mut player, &mut arsenal, Loadout { primary: primary as u8, secondary: other as u8, perk: build.perk, gear: build.gear, parts: Some(parts), ..default() });
    arsenal.current = build.gun as u8;
    (arsenal.cooldown, arsenal.trigger, arsenal.resting) = (0.0, false, (0, 0.0));
    let plates = match catalog.perks[build.perk as usize].effect {
        PerkEffect::Health(extra) => extra,
        _ => 0.0,
    };
    let health = Health::full(100.0 + plates);
    let to = foe - at;
    let off = rng.range(0.17, 0.42) * if rng.chance(0.5) { 1.0 } else { -1.0 };
    let input = PlayerInput { weapon: build.gun as u8, yaw: ((-to.x).atan2(-to.z) + off).rem_euclid(TAU), pitch: rng.range(-0.06, 0.06), ..default() };
    world.entity_mut(who).insert((Transform::from_translation(at), Mover { grounded: true, last: at, last_at: at, ..default() }, health, player, arsenal, input));
}

fn act(app: &mut App, who: Entity, foe: Entity, build: Build, hands: &mut Hands, rng: &mut Rng, unsteady: f32) {
    let world = app.world_mut();
    let catalog = world.resource::<Content>().0.clone();
    let me = world.get::<Transform>(who).unwrap().translation;
    let them = world.get::<Transform>(foe).unwrap().translation;
    let player = world.get::<Player>(who).unwrap().clone();
    let down = world.resource::<MatchState>().is_downed(player.id);
    let hp = world.get::<Health>(who).unwrap().hp;
    let low = world.get::<PlayerInput>(foe).unwrap().stance;
    let arsenal = world.get::<Arsenal>(who).unwrap().clone();
    let mut input = *world.get::<PlayerInput>(who).unwrap();
    hands.seen.push_back(them);
    let past = hands.seen.pop_front().unwrap();
    let before = *hands.seen.front().unwrap();
    // Leads somebody who keeps going, for the delay of the eyes and of the hand both, and not
    // perfectly: only a change of direction leaves the aim behind. (Always trailing a little
    // would make a slightly slower target far too easy.)
    let behind = hands.seen.len() as f32 + unsteady.sqrt() * SLOW / DT;
    let there = past + (before - past) * behind * hands.lead;

    // The other gun when this one is empty: quicker than any reload.
    let current = arsenal.current as usize;
    let other = if build.gun == gun::PISTOL || catalog.weapons[build.gun].class.secondary() { gun::CARBINE } else { gun::PISTOL };
    if arsenal.weapons[current].ammo == 0 && !hands.pistol && arsenal.owns(other) && current == build.gun {
        hands.pistol = true;
        input.weapon = other as u8;
        hands.ads = 0.0;
    }
    let def = &catalog.weapons[current];
    let stats = tuned(&catalog, &player, def, &arsenal.weapons[current]);
    let hip = build.hip && !hands.pistol;
    let quick = if let Some(PerkEffect::Handling(k)) = catalog.perks.get(player.perk as usize).map(|p| p.effect) { k } else { 1.0 };

    hands.reaction -= DT;
    let awake = hands.reaction <= 0.0;
    if awake && !hip {
        hands.ads += (1.0 - hands.ads) * (1.0 - (-DT * 15.0 * stats.handling * quick).exp());
    }

    // The gun climbs; the hand brings it back while it follows the target.
    let kick = hands.recoil.step(arsenal.shots, arsenal.current, || Some((def.class, stats.recoil)), input.stance, input.held(buttons::AIM), DT, (Vec2::ZERO, 0.0));
    input.yaw -= kick.x;
    input.pitch -= kick.y;
    let far = me.distance(them).max(1.0);
    let fov = if hip { 70.0 } else { 70.0 + (stats.ads_fov - 70.0) * hands.ads };
    // Magnified, the same hand is steadier on the target, and slower to find it.
    let shake = unsteady * if hip { 0.017 } else { 0.0135 } * (fov / 70.0).powf(0.6);
    let k = (DT / 0.22).min(1.0);
    hands.noise += -hands.noise * k + Vec2::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * shake * (2.0 * k * 3.0).sqrt();
    let tall = if low == oz_sim::player::stance::PRONE { 0.28 } else if low == oz_sim::player::stance::CROUCH { if build.head { 0.95 } else { 0.7 } } else if build.head { HEAD } else { CHEST };
    let to = there + Vec3::Y * tall - (me + Vec3::Y * input.eye());
    let wanted = Vec2::new((-to.x).atan2(-to.z), (to.y / to.length()).asin()) + hands.noise;
    let turn = (wanted.x - input.yaw + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
    if awake {
        let slow = unsteady.sqrt() * SLOW * (70.0 / fov).powf(0.35);
        let k = 1.0 - (-DT / slow).exp();
        input.yaw = (input.yaw + turn * k).rem_euclid(TAU);
        input.pitch = (input.pitch + (wanted.y - input.pitch) * k).clamp(-1.4, 1.4);
    }

    // Side to side, never quite in time.
    hands.turn -= DT;
    if hands.turn <= 0.0 {
        hands.turn = rng.range(0.3, 0.9);
        hands.strafe = -hands.strafe;
    }
    input.movement = if down { Vec2::ZERO } else { Vec2::new(hands.strafe, 0.0) };

    // Fires once the sights are up and on somebody (or about to be).
    let mut held = 0;
    if !hip && awake {
        held |= buttons::AIM;
    }
    let near = Vec2::new(turn, wanted.y - input.pitch).length() * far;
    hands.click -= DT;
    let on = awake && near < if def.class == GunClass::Shotgun { 0.55 } else { 0.45 } && (hip || hands.ads > 0.86);
    if on {
        let single = !def.auto() || def.class == GunClass::Sniper;
        if !single {
            held |= buttons::FIRE;
        } else if hands.click <= 0.0 && arsenal.cooldown <= DT {
            held |= buttons::FIRE;
            // Nobody clicks faster than this.
            hands.click = if matches!(def.action, Action::Burst(_)) { 0.1 } else { 0.13 };
        }
    }
    if matches!(def.mode, FireMode::Projectile { .. }) && on {
        // A rocket goes to the feet.
        input.pitch = ((there.y + 0.2 - me.y - input.eye()) / far).atan();
    }

    // Gear: medicine when hurt, a knife or a grenade first thing.
    hands.gear_wait -= DT;
    if player.gear_left > 0 && awake && !down {
        match catalog.gear[build.gear as usize].kind {
            GearKind::Stim { .. } if hp < 45.0 && hands.gear_wait <= 0.0 => {
                held |= buttons::GEAR;
                hands.gear_wait = 0.4;
            }
            GearKind::Knife { .. } if far < 22.0 && near < 0.35 && hands.gear_wait <= 0.0 => {
                held |= buttons::GEAR;
                hands.gear_wait = 0.35;
            }
            GearKind::Frag { .. } if far > 8.0 && far < 40.0 && (hands.gear || near < 1.0) => {
                hands.gear_wait = hands.gear_wait.max(0.0);
                let cooked = player.cooking.unwrap_or(0.0);
                if cooked < 1.4 {
                    held = (held & !buttons::FIRE) | buttons::GEAR;
                    hands.gear = true;
                } else {
                    hands.gear = false;
                }
                input.pitch += 0.05;
            }
            _ => {}
        }
    }
    input.buttons = held;
    *world.get_mut::<PlayerInput>(who).unwrap() = input;
}

fn catalog() -> Catalog {
    iron_town::catalog(&deathmatch_rules(7))
}

fn fights(default: usize) -> usize {
    std::env::var("DUEL_N").ok().and_then(|n| n.parse().ok()).unwrap_or(default)
}

/// Every gun carried as a main weapon (or a sidearm, on its own).
fn guns(catalog: &Catalog) -> Vec<usize> {
    (0..catalog.weapons.len()).filter(|i| !matches!(catalog.weapons[*i].class, GunClass::Launcher | GunClass::Tool)).collect()
}

/// How each gun is best used at each distance, against a carbine.
fn styles(catalog: &Catalog, builds: &[Build], n: usize) -> Vec<[usize; RANGES.len()]> {
    let them = Build::plain(catalog, gun::CARBINE);
    let mut questions = Vec::new();
    for build in builds {
        for (range, _) in RANGES {
            for style in 0..4 {
                questions.push(Question { a: build.style(style), b: them, range, fights: n });
            }
        }
    }
    let answers = ask(&questions);
    for (i, styles) in answers.chunks(4).enumerate() {
        println!("STYLE,{},{},{}", catalog.weapons[builds[i / RANGES.len()].gun].name, RANGES[i % RANGES.len()].0, styles.iter().map(|a| format!("{:.2}", a.rate())).collect::<Vec<_>>().join(","));
    }
    answers.chunks(RANGES.len() * 4).map(|gun| std::array::from_fn(|r| (0..4).max_by(|a, b| gun[r * 4 + a].rate().total_cmp(&gun[r * 4 + b].rate())).unwrap())).collect()
}

/// Every build against every other at every distance: prints a line for each build.
fn tournament(catalog: &Catalog, builds: &[Build], styles: &[[usize; RANGES.len()]], n: usize) {
    let mut questions = Vec::new();
    for a in 0..builds.len() {
        for b in a + 1..builds.len() {
            for (r, (range, _)) in RANGES.iter().enumerate() {
                questions.push(Question { a: builds[a].style(styles[a][r]), b: builds[b].style(styles[b][r]), range: *range, fights: n });
            }
        }
    }
    let answers = ask(&questions);
    let mut table = vec![[(0.0f32, 0.0f32, 0.0f32, 0.0f32); RANGES.len()]; builds.len()];
    let mut i = 0;
    for a in 0..builds.len() {
        for b in a + 1..builds.len() {
            for r in 0..RANGES.len() {
                let answer = answers[i];
                i += 1;
                let (x, y) = (&mut table[a][r], answer.rate());
                (x.0, x.1, x.2, x.3) = (x.0 + y, x.1 + 1.0, x.2 + answer.seconds, x.3 + answer.clean);
                let x = &mut table[b][r];
                (x.0, x.1) = (x.0 + 1.0 - y, x.1 + 1.0);
                if n > 0 {
                    println!("PAIR,{},{},{},{y:.3}", catalog.weapons[builds[a].gun].name, catalog.weapons[builds[b].gun].name, RANGES[r].0);
                }
            }
        }
    }
    for (b, build) in builds.iter().enumerate() {
        let rates = table[b].map(|x| x.0 / x.1);
        let all: f32 = rates.iter().zip(RANGES).map(|(r, (_, w))| r * w).sum();
        let how: String = styles[b].iter().map(|s| ["c", "h", "C", "H"][*s]).collect();
        println!("GUN,{},{:?},{all:.3},{},{how},{}:{}:{}:{},{}", catalog.weapons[build.gun].name, catalog.weapons[build.gun].class, rates.map(|r| format!("{r:.3}")).join(","), build.gun, build.parts.map(|p| p.to_string()).concat(), build.perk, build.gear, named(catalog, build));
    }
}

fn named(catalog: &Catalog, build: &Build) -> String {
    let def = &catalog.weapons[build.gun];
    (0..SLOT_COUNT)
        .filter(|s| build.parts[*s] != 0)
        .map(|s| options(def, &catalog.attachments, s).into_iter().find(|o| o.0 == build.parts[s] as usize).map_or("?", |o| o.1))
        .collect::<Vec<_>>()
        .join(" + ")
}

/// How a changed build does against its plain self, over all distances.
fn against_self(plain: &[(Build, Build, [usize; RANGES.len()])], n: usize) -> Vec<(f32, [f32; RANGES.len()])> {
    let questions: Vec<Question> = plain.iter().flat_map(|(a, b, style)| RANGES.iter().enumerate().map(|(r, (range, _))| Question { a: a.style(style[r]), b: b.style(style[r]), range: *range, fights: n })).collect();
    ask(&questions).chunks(RANGES.len()).map(|c| {
        let rates: [f32; RANGES.len()] = std::array::from_fn(|r| c[r].rate());
        (rates.iter().zip(RANGES).map(|(r, (_, w))| r * w).sum(), rates)
    }).collect()
}

/// Every option of every slot (but the standard ones) on these builds.
fn choices(catalog: &Catalog, build: &Build) -> Vec<(usize, u8, &'static str)> {
    let def = &catalog.weapons[build.gun];
    (0..SLOT_COUNT).flat_map(|s| options(def, &catalog.attachments, s).into_iter().map(move |o| (s, o.0 as u8, o.1))).filter(|(s, o, _)| *o != build.parts[*s]).collect()
}

#[test]
#[ignore]
fn duels() {
    let catalog = catalog();
    let started = std::time::Instant::now();
    let mut guns = guns(&catalog);
    if let Ok(only) = std::env::var("DUEL_GUNS") {
        guns.retain(|g| only.split(',').any(|o| o.parse() == Ok(*g)));
    }
    let plain: Vec<Build> = guns.iter().map(|g| Build::plain(&catalog, *g)).collect();
    match std::env::var("DUEL").unwrap_or("guns".into()).as_str() {
        // How the fighters themselves do: how long it takes them, and how much of what they
        // fire is worth a hit on the chest.
        "check" => {
            for build in &plain {
                let questions: Vec<Question> = RANGES.iter().map(|(range, _)| Question { a: *build, b: *build, range: *range, fights: fights(60) }).collect();
                let def = &catalog.weapons[build.gun];
                let full = def.damage * def.pellets as f32;
                println!("CHECK,{},{}", def.name, ask(&questions).iter().map(|a| format!("{:.2}s {:.0}%", a.seconds / a.clean.max(1.0), 100.0 * a.hurt / a.shots.max(1.0) / full)).collect::<Vec<_>>().join(","));
            }
        }
        "guns" => {
            let styles = styles(&catalog, &plain, fights(40) * 2);
            tournament(&catalog, &plain, &styles, fights(40));
        }
        // Launchers, which are carried beside a main gun, against a carbine.
        "launchers" => {
            let tubes: Vec<Build> = (0..catalog.weapons.len()).filter(|i| catalog.weapons[*i].class == GunClass::Launcher && *i != iron_town::ANTI_AIR).map(|g| Build::plain(&catalog, g)).collect();
            styles(&catalog, &tubes, fights(200));
        }
        "styles" => _ = styles(&catalog, &plain, fights(200)),
        "parts" | "builds" => {
            let n = fights(60);
            let styles_plain = styles(&catalog, &plain, n);
            let mut asked = Vec::new();
            for (build, style) in plain.iter().zip(&styles_plain) {
                for (s, option, name) in choices(&catalog, build) {
                    let mut with = *build;
                    with.parts[s] = option;
                    asked.push(((with, *build, *style), s, option, name));
                }
            }
            let rates = against_self(&asked.iter().map(|a| a.0).collect::<Vec<_>>(), n);
            for ((what, s, _, name), (all, each)) in asked.iter().zip(&rates) {
                println!("PART,{},{s},{name},{all:.3},{}", catalog.weapons[what.0.gun].name, each.map(|r| format!("{r:.3}")).join(","));
            }
            if std::env::var("DUEL").unwrap() == "builds" {
                // The best of each slot together, where it is better than nothing by more than luck.
                let mut best = plain.clone();
                for build in &mut best {
                    for s in 0..SLOT_COUNT {
                        // (Half by how it does on this gun, half on all guns of its kind: less luck in it.)
                        let class = catalog.weapons[build.gun].class;
                        let score = |option: u8| {
                            let of = |own: bool| {
                                let rates: Vec<f32> = asked.iter().zip(&rates).filter(|((a, slot, o, _), _)| *slot == s && *o == option && if own { a.0.gun == build.gun } else { catalog.weapons[a.0.gun].class == class }).map(|(_, r)| r.0).collect();
                                rates.iter().sum::<f32>() / rates.len().max(1) as f32
                            };
                            0.5 * (of(true) + of(false))
                        };
                        let top = choices(&catalog, build).into_iter().filter(|c| c.0 == s).map(|c| (c.1, score(c.1))).max_by(|a, b| a.1.total_cmp(&b.1));
                        if let Some((option, rate)) = top && rate > 0.515 {
                            build.parts[s] = option;
                        }
                    }
                }
                let styles = styles(&catalog, &best, n);
                tournament(&catalog, &best, &styles, fights(40));
            }
        }
        // Whole loadouts against each other: `DUEL_BUILDS=gun:parts:perk:gear;...`, the parts
        // as seven digits.
        "loadouts" => {
            let builds: Vec<Build> = std::env::var("DUEL_BUILDS").expect("DUEL_BUILDS").split(';').map(|text| {
                let field: Vec<&str> = text.split(':').collect();
                let number = |i: usize| field[i].parse::<u8>().expect("a number");
                let mut build = Build { perk: number(2), gear: number(3), ..Build::plain(&catalog, number(0) as usize) };
                for (part, digit) in build.parts.iter_mut().zip(field[1].bytes()) {
                    *part = digit - b'0';
                }
                build
            }).collect();
            let styles = styles(&catalog, &builds, fights(60));
            tournament(&catalog, &builds, &styles, fights(60));
        }
        what @ ("perks" | "gear") => {
            let n = fights(400);
            let some = [gun::CARBINE, gun::SMG, gun::SHOTGUN, gun::SNIPER, gun::DMR, gun::LIGHT_LMG];
            let some: Vec<Build> = some.iter().map(|g| Build::plain(&catalog, *g)).collect();
            let styles = styles(&catalog, &some, 100);
            let count = if what == "perks" { catalog.perks.len() } else { catalog.gear.len() };
            let mut asked = Vec::new();
            for i in 0..count as u8 {
                for (build, style) in some.iter().zip(&styles) {
                    let with = if what == "perks" { Build { perk: i, ..*build } } else { Build { gear: i, ..*build } };
                    asked.push((with, *build, *style));
                }
            }
            let rates = against_self(&asked, n);
            for (i, rows) in rates.chunks(some.len()).enumerate() {
                let name = if what == "perks" { catalog.perks[i].name } else { catalog.gear[i].name };
                let all = rows.iter().map(|r| r.0).sum::<f32>() / rows.len() as f32;
                let each: [f32; RANGES.len()] = std::array::from_fn(|r| rows.iter().map(|x| x.1[r]).sum::<f32>() / rows.len() as f32);
                println!("{},{name},{all:.3},{},{}", what.to_uppercase(), each.map(|r| format!("{r:.3}")).join(","), rows.iter().map(|r| format!("{:.3}", r.0)).collect::<Vec<_>>().join(","));
            }
        }
        other => panic!("DUEL={other}?"),
    }
    eprintln!("{:.0} s", started.elapsed().as_secs_f32());
}
