//! Visuals for simulated entities.
//!
//! The simulation spawns bare gameplay components; this module notices them
//! (`Added<T>`) and attaches baked models. Because clients reconstruct the
//! same components from snapshots, the code is identical for host and client.

use crate::{
    ClientSet,
    art::{AnimPart, Art, Baked, LegGroup},
    tactical::{GearAppearance, PickupModels},
};
use bevy::{light::NotShadowCaster, prelude::*};
use oz_core::content::ShotLook;
use oz_sim::prelude::*;

/// Per-match baked models, indexed like the catalog.
#[derive(Resource, Default)]
pub struct Models {
    enemies: Vec<Baked>,
    pub(crate) structures: Vec<Baked>,
    stations: Vec<Baked>,
    ore: Vec<Baked>,
}

/// Animation state on a model root.
#[derive(Component, Default)]
pub struct Motion {
    last: Vec3,
    /// Walk cycle position.
    phase: f32,
    stride: f32,
    /// 1 right after an attack or shot, decaying to 0.
    kick: f32,
    counter: u8,
}

pub struct ActorsPlugin;

#[derive(Component)]
struct SpinningKnife;

impl Plugin for ActorsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Models>()
            .init_resource::<RecentBolts>()
            .init_resource::<AirModels>()
            .add_systems(OnEnter(MatchPhase::Active), bake_models)
            .add_systems(Update, (attach, remember_bolts, track_motion, animate_legs, animate_parts, spin_knives, spin_rotors, size_ore).chain().in_set(ClientSet::Present).run_if(in_state(MatchPhase::Active)));
    }
}

fn ore_model(ore: Ore) -> BlockModel {
    let (paint, glow) = match ore {
        Ore::Iron => (Paint::Iron, Paint::Spark),
        Ore::Copper => (Paint::Copper, Paint::Glow),
        Ore::Aether => (Paint::Teal, Paint::Aether),
    };
    BlockModel::new()
        .shard(Paint::Rock, [0.0, 0.3, 0.0], [0.95, 0.5, 0.85])
        .shard(paint, [0.25, 0.75, 0.1], [0.4, 0.55, 0.38])
        .shard(paint, [-0.35, 0.6, -0.2], [0.32, 0.42, 0.3])
        .shard(paint, [0.0, 0.55, 0.42], [0.28, 0.36, 0.26])
        .shard(glow, [0.28, 1.2, 0.1], [0.12, 0.2, 0.12])
        .shard(glow, [-0.36, 0.95, -0.2], [0.09, 0.15, 0.09])
}

fn bake_models(content: Res<Content>, art: Res<Art>, mut meshes: ResMut<Assets<Mesh>>, mut models: ResMut<Models>) {
    *models = Models {
        enemies: content.enemies.iter().map(|e| art.bake(&e.model, &mut meshes)).collect(),
        structures: content.structures.iter().map(|s| art.bake(&s.model, &mut meshes)).collect(),
        stations: content.stations.iter().map(|s| art.bake(&s.model, &mut meshes)).collect(),
        ore: Ore::ALL.into_iter().map(|ore| art.bake(&ore_model(ore), &mut meshes)).collect(),
    };
}

/// Killstreak aircraft and their payloads, nose toward -Z, in the owner's team colours.
fn air_model(look: ShotLook, team: u8) -> BlockModel {
    let paint = crate::avatar::team_paint(team.min(2));
    let light = crate::avatar::team_light(team.min(2));
    match look {
        // A swept-wing attack jet: long nose, delta wings, twin tails, hot exhaust.
        ShotLook::Jet => BlockModel::new()
            .cube(Paint::Dark, [0.0, 0.0, 0.0], [1.3, 1.1, 8.5])
            .shard(Paint::Dark, [0.0, 0.0, -5.0], [0.9, 0.8, 2.2])
            .cube(Paint::Glow, [0.0, 0.45, -2.6], [0.6, 0.35, 1.6])
            .cube(paint, [-2.6, -0.1, 1.2], [4.2, 0.18, 2.4])
            .rotated([0.0, 28.0, 0.0])
            .cube(paint, [2.6, -0.1, 1.2], [4.2, 0.18, 2.4])
            .rotated([0.0, -28.0, 0.0])
            .cube(paint, [-0.7, 1.1, 3.6], [0.15, 1.6, 1.5])
            .rotated([0.0, 0.0, -14.0])
            .cube(paint, [0.7, 1.1, 3.6], [0.15, 1.6, 1.5])
            .rotated([0.0, 0.0, 14.0])
            .cube(Paint::Steel, [0.0, -0.1, 3.8], [3.4, 0.14, 1.0])
            .cylinder(Paint::Spark, [0.0, 0.0, 4.4], [0.55, 0.3, 0.55])
            .rotated([90.0, 0.0, 0.0])
            .cube(light, [-4.4, -0.05, 2.2], [0.3, 0.2, 0.3])
            .cube(light, [4.4, -0.05, 2.2], [0.3, 0.2, 0.3]),
        // A black flying wing: two swept panels, a hump of a cockpit, no tail at all.
        ShotLook::Bomber => {
            let mut m = BlockModel::new().shard(Paint::Dark, [0.0, 0.1, -0.6], [3.4, 1.5, 7.4]).cube(Paint::Glow, [0.0, 0.62, -2.0], [0.9, 0.16, 0.7]).cube(Paint::Iron, [0.0, -0.45, 0.4], [1.8, 0.12, 3.2]);
            for side in [-1.0, 1.0] {
                m = m
                    .cube(Paint::Dark, [side * 4.6, 0.0, 1.3], [8.4, 0.3, 3.0])
                    .rotated([0.0, side * -32.0, 0.0])
                    .cube(Paint::Iron, [side * 2.0, 0.42, 0.7], [1.3, 0.4, 2.4])
                    .cube(Paint::Spark, [side * 2.0, 0.42, 2.0], [0.9, 0.16, 0.2])
                    .cube(light, [side * 8.0, 0.05, 3.6], [0.25, 0.14, 0.25]);
            }
            m
        }
        // An attack helicopter: a narrow two-seat body, stub wings with pods, a chin gun, a long
        // tail. (Its rotors turn: see `Rotor`.)
        ShotLook::Heli => {
            let mut m = BlockModel::new()
                .cube(Paint::Olive, [0.0, 0.0, 0.3], [1.3, 1.7, 4.2])
                .shard(Paint::Olive, [0.0, -0.25, -2.6], [1.15, 1.2, 2.2])
                .cube(Paint::Glow, [0.0, 0.62, -1.5], [0.92, 0.62, 1.5])
                .rotated([-9.0, 0.0, 0.0])
                .cube(Paint::Dark, [0.0, 0.62, -0.9], [1.0, 0.7, 0.14])
                .cube(Paint::Dark, [0.0, 1.05, 0.9], [1.1, 0.7, 2.4])
                .cylinder(Paint::Iron, [0.0, 1.65, 0.5], [0.26, 0.7, 0.26])
                .cube(Paint::Olive, [0.0, 0.35, 5.0], [0.46, 0.55, 5.6])
                .cube(paint, [0.0, 1.15, 7.7], [0.18, 1.9, 1.0])
                .rotated([22.0, 0.0, 0.0])
                .cube(Paint::Olive, [0.0, 0.4, 6.9], [2.6, 0.12, 0.7])
                .cube(paint, [0.0, 0.1, 1.9], [1.34, 0.5, 0.5])
                .cylinder(Paint::Dark, [0.0, -1.0, -2.0], [0.4, 0.3, 0.4])
                .cylinder(Paint::Iron, [0.0, -1.1, -2.9], [0.13, 1.6, 0.13])
                .rotated([90.0, 0.0, 0.0]);
            for side in [-1.0, 1.0] {
                m = m
                    .cube(Paint::Olive, [side * 1.5, -0.1, 0.6], [2.0, 0.16, 1.0])
                    .cylinder(Paint::Dark, [side * 1.6, -0.45, 0.5], [0.52, 1.7, 0.52])
                    .rotated([90.0, 0.0, 0.0])
                    .cylinder(Paint::Iron, [side * 0.72, 0.95, 1.7], [0.5, 1.5, 0.5])
                    .rotated([90.0, 0.0, 0.0])
                    .cube(light, [side * 2.5, -0.1, 0.3], [0.12, 0.14, 0.2])
                    .segment(Paint::Dark, [side * 0.5, -0.8, -0.8], [side * 0.95, -1.5, -0.8], 0.14)
                    .cylinder(Paint::Dark, [side * 0.98, -1.5, -0.8], [0.6, 0.2, 0.6])
                    .rotated([0.0, 0.0, 90.0]);
            }
            m
        }
        // A slow, straight-winged radar plane with a big dish on its back.
        ShotLook::RadarPlane => BlockModel::new()
            .cube(Paint::Steel, [0.0, 0.0, 0.0], [1.5, 1.4, 9.0])
            .shard(Paint::Steel, [0.0, 0.0, -5.0], [1.1, 1.0, 1.6])
            .cube(paint, [0.0, 0.0, -0.5], [15.0, 0.22, 1.8])
            .cube(paint, [0.0, 1.0, 4.0], [0.2, 2.0, 1.6])
            .cube(Paint::Steel, [0.0, 0.2, 4.2], [4.6, 0.16, 1.1])
            .cylinder(Paint::Dark, [0.0, 1.7, 0.6], [4.0, 0.45, 4.0])
            .cylinder(light, [0.0, 1.95, 0.6], [3.2, 0.06, 3.2])
            .cube(Paint::Dark, [0.0, 1.05, 0.6], [0.3, 0.8, 0.3])
            .cylinder(Paint::Metal, [-3.8, 0.0, -1.7], [1.6, 0.1, 1.6])
            .rotated([90.0, 0.0, 0.0])
            .cylinder(Paint::Metal, [3.8, 0.0, -1.7], [1.6, 0.1, 1.6])
            .rotated([90.0, 0.0, 0.0])
            .cube(Paint::Dark, [-3.8, 0.0, -0.9], [0.6, 0.6, 1.6])
            .cube(Paint::Dark, [3.8, 0.0, -0.9], [0.6, 0.6, 1.6]),
        // A quadcopter: a body, four arms and rotor discs, a red eye.
        ShotLook::Drone => {
            let mut m = BlockModel::new().cube(paint, [0.0, 0.0, 0.0], [0.6, 0.22, 0.7]).shard(Paint::Red, [0.0, -0.05, -0.38], [0.14, 0.14, 0.1]).cube(Paint::Dark, [0.0, -0.2, 0.0], [0.18, 0.18, 0.4]);
            for (x, z) in [(-0.55, -0.55), (0.55, -0.55), (-0.55, 0.55), (0.55, 0.55)] {
                m = m.segment(Paint::Dark, [0.0, 0.05, 0.0], [x, 0.1, z], 0.06).cylinder(Paint::Steel, [x, 0.16, z], [0.5, 0.03, 0.5]).cylinder(light, [x, 0.12, z], [0.1, 0.06, 0.1]);
            }
            m
        }
        // A finned bomb, nose first.
        ShotLook::Bomb => BlockModel::new()
            .cylinder(Paint::Iron, [0.0, 0.0, 0.0], [0.42, 1.4, 0.42])
            .rotated([90.0, 0.0, 0.0])
            .shard(Paint::Iron, [0.0, 0.0, -0.85], [0.36, 0.36, 0.4])
            .cube(Paint::Dark, [0.0, 0.0, 0.85], [0.8, 0.06, 0.4])
            .cube(Paint::Dark, [0.0, 0.0, 0.85], [0.06, 0.8, 0.4])
            .cube(Paint::Gold, [0.0, 0.0, -0.3], [0.44, 0.44, 0.08]),
        // A sentry gun: a tripod, an ammo box, a turret head with a long barrel and a team light.
        ShotLook::Sentry => BlockModel::new()
            .segment(Paint::Dark, [0.0, -0.3, 0.0], [0.0, -0.9, -0.55], 0.05)
            .segment(Paint::Dark, [0.0, -0.3, 0.0], [0.48, -0.9, 0.28], 0.05)
            .segment(Paint::Dark, [0.0, -0.3, 0.0], [-0.48, -0.9, 0.28], 0.05)
            .cylinder(Paint::Steel, [0.0, -0.22, 0.0], [0.22, 0.16, 0.22])
            .cube(paint, [0.0, 0.0, 0.05], [0.5, 0.36, 0.62])
            .cube(Paint::Iron, [0.32, -0.04, 0.1], [0.16, 0.24, 0.34])
            .cylinder(Paint::Dark, [0.0, 0.04, -0.62], [0.09, 0.7, 0.09])
            .rotated([90.0, 0.0, 0.0])
            .cube(Paint::Dark, [0.0, 0.04, -0.95], [0.14, 0.14, 0.12])
            .cube(light, [0.0, 0.2, 0.26], [0.18, 0.06, 0.08])
            .shard(Paint::Red, [0.0, 0.12, -0.34], [0.1, 0.08, 0.06]),
        // An artillery shell with a glowing tail.
        _ => BlockModel::new()
            .cylinder(Paint::Gold, [0.0, 0.0, 0.0], [0.24, 0.9, 0.24])
            .rotated([90.0, 0.0, 0.0])
            .shard(Paint::Iron, [0.0, 0.0, -0.55], [0.22, 0.22, 0.3])
            .shard(Paint::Spark, [0.0, 0.0, 0.6], [0.2, 0.2, 0.4]),
    }
}

/// A portrait of a killstreak, nose toward -Z: the machine itself, or what it brings.
pub(crate) fn streak_portrait(id: u8) -> BlockModel {
    use oz_sim::killstreak::reward;
    let (team, enemy) = (0, 1);
    match id {
        reward::UAV => air_model(ShotLook::RadarPlane, team),
        reward::COUNTER_UAV => air_model(ShotLook::RadarPlane, enemy),
        // The advanced one over the edge of a cloud.
        reward::ADVANCED_UAV => {
            let mut m = air_model(ShotLook::RadarPlane, team);
            for (x, z, s) in [(-7.0, 3.0, 5.0), (-3.0, 5.0, 6.5), (2.5, 4.4, 7.5), (7.5, 3.2, 5.4), (0.0, 1.5, 4.6)] {
                m = m.shard(Paint::Porcelain, [x, -3.6, z - 3.0], [s, s * 0.42, s * 0.8]);
            }
            m
        }
        reward::AIRSTRIKE => {
            let mut m = air_model(ShotLook::Jet, team);
            for k in 0..3 {
                m = m.merged(&air_model(ShotLook::Bomb, team), [0.0, -2.0 - k as f32 * 0.9, 1.5 + k as f32 * 2.2]);
            }
            m
        }
        reward::NAPALM => {
            let mut m = air_model(ShotLook::Jet, enemy);
            for k in 0..26 {
                let (a, z) = (k as f32 * 2.4, 6.5 - k as f32 * 0.5);
                let h = 1.1 + (a * 1.7).sin().abs() * 2.2;
                let paint = [Paint::Rust, Paint::Copper, Paint::Gold, Paint::Glow][k % 4];
                m = m.cone(paint, [a.sin() * 1.3, -5.0 + h * 0.5, z], [0.9, h, 0.9]).rotated([a.cos() * 9.0, 0.0, a.sin() * 9.0]);
            }
            m
        }
        reward::STEALTH => air_model(ShotLook::Bomber, team),
        reward::DRONE => air_model(ShotLook::Drone, team),
        // Diving, nose first.
        reward::DRONE_STRIKE => {
            let mut m = air_model(ShotLook::Drone, enemy);
            m = m.cylinder(Paint::Iron, [0.0, -0.3, -0.1], [0.24, 0.7, 0.24]).rotated([90.0, 0.0, 0.0]).cone(Paint::Red, [0.0, -0.3, -0.56], [0.24, 0.24, 0.24]).rotated([-90.0, 0.0, 0.0]);
            m
        }
        reward::SWARM => {
            let mut m = BlockModel::new();
            for (x, y, z) in [(0.0, 0.0, -1.6), (-1.5, 0.5, -0.4), (1.5, 0.35, -0.3), (-0.6, 0.95, 1.2), (1.0, 1.15, 1.6), (-2.1, 1.25, 1.7)] {
                m = m.merged(&air_model(ShotLook::Drone, team), [x, y, z]);
            }
            m
        }
        reward::SENTRY => air_model(ShotLook::Sentry, team),
        reward::HELICOPTER => {
            let mut m = air_model(ShotLook::Heli, team);
            for turn in [28.0, 118.0] {
                m = m.cube(Paint::Dark, [0.0, 2.05, 0.5], [11.2, 0.05, 0.42]).rotated([0.0, turn, 0.0]);
                m = m.cube(Paint::Dark, [0.24, 1.5, 7.9], [0.05, 2.2, 0.16]).rotated([turn, 0.0, 0.0]);
            }
            m
        }
        reward::ARTILLERY => {
            let shell = air_model(ShotLook::Shell, team);
            BlockModel::new().merged(&shell, [-0.42, 0.0, 0.1]).merged(&shell, [0.0, 0.1, -0.35]).merged(&shell, [0.42, -0.04, 0.2])
        }
        // A tube on a baseplate and two legs, a bomb waiting beside it.
        reward::MORTAR => BlockModel::new()
            .cylinder(Paint::Dark, [0.0, 0.03, 0.42], [0.62, 0.06, 0.62])
            .segment(Paint::Olive, [0.0, 0.08, 0.4], [0.0, 1.15, -0.22], 0.17)
            .segment(Paint::Iron, [0.0, 1.05, -0.16], [0.0, 1.19, -0.25], 0.2)
            .segment(Paint::Dark, [0.0, 0.8, -0.03], [0.34, 0.0, -0.5], 0.05)
            .segment(Paint::Dark, [0.0, 0.8, -0.03], [-0.34, 0.0, -0.5], 0.05)
            .cube(Paint::Glow, [0.13, 0.72, 0.03], [0.08, 0.12, 0.08])
            .cylinder(Paint::Olive, [0.62, 0.22, 0.2], [0.16, 0.3, 0.16])
            .cone(Paint::Gold, [0.62, 0.44, 0.2], [0.15, 0.16, 0.15])
            .cube(Paint::Dark, [0.62, 0.03, 0.2], [0.18, 0.08, 0.03])
            .cube(Paint::Dark, [0.62, 0.03, 0.2], [0.03, 0.08, 0.18]),
        // Three canisters, one of them going off.
        reward::SMOKE => {
            let mut m = BlockModel::new();
            for (x, z, tilt) in [(-0.34, 0.1, 0.0), (0.04, -0.06, 0.0), (0.42, 0.16, 0.0)] {
                m = m
                    .cylinder(Paint::Concrete, [x, 0.3, z], [0.28, 0.6, 0.28])
                    .rotated([0.0, tilt, 0.0])
                    .cylinder(Paint::Olive, [x, 0.36, z], [0.29, 0.12, 0.29])
                    .cylinder(Paint::Dark, [x, 0.63, z], [0.2, 0.08, 0.2])
                    .cube(Paint::Metal, [x + 0.12, 0.56, z], [0.04, 0.26, 0.07]);
            }
            for (x, y, s) in [(0.04, 0.8, 0.18), (0.08, 0.96, 0.26), (0.0, 1.14, 0.34), (0.24, 1.26, 0.36), (-0.2, 1.34, 0.4), (0.08, 1.48, 0.48), (0.4, 1.5, 0.36), (-0.06, 1.72, 0.4), (0.28, 1.76, 0.38)] {
                m = m.shard(if s > 0.45 { Paint::Porcelain } else { Paint::Haze }, [x, y, -0.06], [s, s, s]);
            }
            m
        }
        // A crate under its parachute.
        reward::SUPPLY => {
            let mut m = BlockModel::new()
                .cube(Paint::Olive, [0.0, 0.0, 0.0], [1.3, 0.8, 0.9])
                .cube(Paint::Dark, [0.0, 0.0, 0.0], [0.12, 0.84, 0.94])
                .cube(Paint::Dark, [0.0, 0.28, 0.0], [1.34, 0.07, 0.94])
                .cube(Paint::White, [0.36, 0.0, -0.46], [0.3, 0.09, 0.02])
                .cube(Paint::White, [0.36, 0.0, -0.46], [0.09, 0.3, 0.02]);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let (s, c) = a.sin_cos();
                m = m.segment(Paint::White, [s * 0.5, 0.4, c * 0.35], [s * 1.6, 2.3, c * 1.6], 0.025);
                m = m.cube(if k % 2 == 0 { crate::avatar::team_paint(team) } else { Paint::White }, [s * 1.06, 2.72, c * 1.06], [1.05, 0.06, 1.35]).rotated([24.0, a.to_degrees(), 0.0]);
            }
            m.cylinder(crate::avatar::team_paint(team), [0.0, 3.0, 0.0], [1.3, 0.1, 1.3])
        }
        // A plate carrier on a stand.
        reward::ARMOR => {
            let mut m = BlockModel::new()
                .cube(Paint::Olive, [0.0, 0.0, 0.0], [0.94, 1.1, 0.46])
                .plate(Paint::Steel, 0.0, [0.42, -0.27], [-0.36, -0.31], 0.72, 0.1)
                .plate(Paint::Steel, 0.0, [0.66, -0.2], [0.44, -0.29], 0.5, 0.1)
                .cube(Paint::Dark, [0.0, -0.46, -0.27], [0.9, 0.2, 0.12])
                .cylinder(Paint::Dark, [0.0, 0.72, 0.02], [0.44, 0.24, 0.4])
                .cube(crate::avatar::team_light(team), [0.0, 0.24, -0.345], [0.3, 0.06, 0.03]);
            for s in [-1.0, 1.0] {
                m = m
                    .cube(Paint::Steel, [s * 0.62, 0.4, 0.0], [0.34, 0.42, 0.52])
                    .rotated([0.0, 0.0, s * -14.0])
                    .cube(Paint::Dark, [s * 0.32, 0.62, 0.0], [0.16, 0.14, 0.5])
                    .cube(Paint::Iron, [s * 0.25, -0.46, -0.34], [0.2, 0.22, 0.1]);
            }
            m
        }
        // A pulse coil: a mast, rings, a white-hot head and arcs coming off it.
        reward::EMP => {
            let mut m = BlockModel::new().cylinder(Paint::Dark, [0.0, 0.1, 0.0], [1.2, 0.2, 1.2]).cylinder(Paint::Iron, [0.0, 0.8, 0.0], [0.26, 1.4, 0.26]);
            for k in 0..4 {
                m = m.cylinder(Paint::Copper, [0.0, 0.45 + k as f32 * 0.24, 0.0], [0.86 - k as f32 * 0.12, 0.09, 0.86 - k as f32 * 0.12]);
            }
            m = m.shard(Paint::Aether, [0.0, 1.66, 0.0], [0.4, 0.4, 0.4]);
            for k in 0..6 {
                let (s, c) = (k as f32 * 1.047 + 0.3).sin_cos();
                m = m
                    .segment(Paint::Blue, [s * 0.16, 1.68, c * 0.16], [s * 0.46, 1.95, c * 0.46], 0.045)
                    .segment(Paint::Blue, [s * 0.46, 1.95, c * 0.46], [s * 0.62, 1.68, c * 0.62], 0.04)
                    .segment(Paint::Blue, [s * 0.62, 1.68, c * 0.62], [s * 0.86, 1.8, c * 0.86], 0.03);
            }
            m
        }
        // The big one: a fat bomb with a hazard band and boxed fins.
        reward::NUKE => {
            let mut m = BlockModel::new()
                .cylinder(Paint::Olive, [0.0, 0.0, 0.0], [1.5, 2.3, 1.5])
                .rotated([90.0, 0.0, 0.0])
                .cylinder(Paint::Olive, [0.0, 0.0, -1.3], [1.36, 0.34, 1.36])
                .rotated([90.0, 0.0, 0.0])
                .cylinder(Paint::Olive, [0.0, 0.0, -1.56], [1.1, 0.26, 1.1])
                .rotated([90.0, 0.0, 0.0])
                .cylinder(Paint::Red, [0.0, 0.0, -1.76], [0.74, 0.2, 0.74])
                .rotated([90.0, 0.0, 0.0])
                .cylinder(Paint::Dark, [0.0, 0.0, -1.9], [0.3, 0.12, 0.3])
                .rotated([90.0, 0.0, 0.0])
                .cylinder(Paint::Gold, [0.0, 0.0, -0.55], [1.53, 0.34, 1.53])
                .rotated([90.0, 0.0, 0.0])
                .cylinder(Paint::Dark, [0.0, 0.0, -0.85], [1.54, 0.08, 1.54])
                .rotated([90.0, 0.0, 0.0])
                .cylinder(Paint::Dark, [0.0, 0.0, -0.25], [1.54, 0.08, 1.54])
                .rotated([90.0, 0.0, 0.0])
                .cone(Paint::Olive, [0.0, 0.0, 1.65], [1.5, 1.2, 1.5])
                .rotated([90.0, 0.0, 0.0])
                .cylinder(Paint::Dark, [0.0, 0.0, 2.2], [1.5, 0.1, 1.5])
                .rotated([90.0, 0.0, 0.0]);
            for turn in [45.0, 135.0] {
                m = m.cube(Paint::Iron, [0.0, 0.0, 1.95], [2.1, 0.08, 0.9]).rotated([0.0, 0.0, turn]);
            }
            m
        }
        _ => BlockModel::new(),
    }
}

/// The models of aircraft and bombs, by look and team.
#[derive(Resource, Default)]
pub(crate) struct AirModels(bevy::platform::collections::HashMap<(u8, u8), crate::art::Baked>);

/// Aircraft and bombs get real models (the host's aircraft are not projectiles; clients' are).
pub(crate) fn air_craft(commands: &mut Commands, art: &Art, meshes: &mut Assets<Mesh>, models: &mut AirModels, entity: Entity, look: ShotLook, team: u8) {
    let baked = models.0.entry((look as u8, team)).or_insert_with(|| art.bake(&air_model(look, team), meshes)).clone();
    commands.entity(entity).insert(Visibility::Inherited);
    art.spawn(commands, entity, &baked);
    if look != ShotLook::Heli {
        return;
    }
    for (k, (at, axis, size)) in [(Vec3::new(0.0, 2.02, 0.5), Vec3::Y, 5.6f32), (Vec3::new(0.24, 1.5, 7.9), Vec3::X, 1.1)].into_iter().enumerate() {
        let blades = models.0.entry((200 + k as u8, 0)).or_insert_with(|| {
            let mut m = BlockModel::new().cylinder(Paint::Iron, [0.0, 0.0, 0.0], [size * 0.09, 0.16, size * 0.09]);
            for turn in [0.0, 90.0] {
                m = m.cube(Paint::Dark, [0.0, 0.05, 0.0], [size * 2.0, 0.05, size * 0.075]).rotated([0.0, turn, 0.0]);
            }
            art.bake(&m, meshes)
        }).clone();
        let up = Quat::from_rotation_arc(Vec3::Y, axis);
        let rotor = commands.spawn((Rotor, Transform::from_translation(at).with_rotation(up), Visibility::Inherited, ChildOf(entity))).id();
        art.spawn(commands, rotor, &blades);
    }
}

#[allow(clippy::too_many_arguments)]
fn attach(
    mut commands: Commands,
    art: Res<Art>,
    models: Res<Models>,
    content: Res<Content>,
    enemies: Query<(Entity, &Enemy, &Transform), Added<Enemy>>,
    structures: Query<(Entity, &Structure), Added<Structure>>,
    stations: Query<(Entity, &Station), Added<Station>>,
    ores: Query<(Entity, &OreNode), Added<OreNode>>,
    shots: Query<(Entity, &Projectile), Added<Projectile>>,
    mines: Query<Entity, Added<oz_sim::combat::Mine>>,
    mut equipment: ResMut<PickupModels>,
    (aircraft, mut meshes, mut air): (Query<(Entity, &oz_sim::killstreak::Aircraft), (Added<oz_sim::killstreak::Aircraft>, Without<Projectile>)>, ResMut<Assets<Mesh>>, ResMut<AirModels>),
    shooters: Query<(&Player, &Arsenal)>,
) {
    for (entity, craft) in &aircraft {
        air_craft(&mut commands, &art, &mut meshes, &mut air, entity, craft.look, craft.team);
    }
    for entity in &mines {
        art.spawn(&mut commands, entity, equipment.get(GearAppearance::Mine, &art, &mut meshes));
    }
    for (entity, enemy, transform) in &enemies {
        let Some(baked) = models.enemies.get(enemy.kind as usize) else { continue };
        art.spawn(&mut commands, entity, baked);
        let stride = content.enemies[enemy.kind as usize].radius * 0.3;
        commands.entity(entity).insert(Motion { last: transform.translation, stride, counter: enemy.attacks, ..default() });
    }
    for (entity, structure) in &structures {
        if let Some(baked) = models.structures.get(structure.kind as usize) {
            art.spawn(&mut commands, entity, baked);
            commands.entity(entity).insert(Motion { counter: structure.shots, ..default() });
        }
    }
    for (entity, station) in &stations {
        if let Some(baked) = models.stations.get(station.kind as usize) {
            art.spawn(&mut commands, entity, baked);
        }
    }
    for (entity, node) in &ores {
        art.spawn(&mut commands, entity, &models.ore[node.ore as usize]);
    }
    for (entity, look, team, owner) in shots.iter().map(|(e, s)| (e, s.look, s.team, s.owner)) {
        if look.is_air() {
            air_craft(&mut commands, &art, &mut meshes, &mut air, entity, look, team);
            continue;
        }
        let gear = match look {
            ShotLook::Grenade => Some(GearAppearance::Frag),
            ShotLook::Canister => Some(GearAppearance::Smoke),
            ShotLook::FlashCanister => Some(GearAppearance::Flash),
            ShotLook::Mine => Some(GearAppearance::Mine),
            ShotLook::Knife => Some(GearAppearance::Knife),
            _ => None,
        };
        if let Some(gear) = gear {
            commands.entity(entity).insert(Visibility::Inherited);
            let pose = match gear {
                GearAppearance::Mine => Transform::IDENTITY,
                GearAppearance::Knife => Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
                _ => Transform::from_xyz(0.0, -0.2, 0.0),
            };
            let model = commands.spawn((pose, Visibility::Inherited, ChildOf(entity))).id();
            if gear == GearAppearance::Knife {
                commands.entity(model).insert(SpinningKnife);
            }
            art.spawn(&mut commands, model, equipment.get(gear, &art, &mut meshes));
            continue;
        }
        // A plasma bolt burns in the colour of the gun that fired it: a glowing shell round a
        // white-hot core that pokes out fore and aft, with a faint crossed halo.
        let tint = (look == ShotLook::Bolt)
            .then(|| owner.and_then(|id| shooters.iter().find(|(p, _)| p.id == id)))
            .flatten()
            .and_then(|(_, arsenal)| content.weapons.get(arsenal.current as usize))
            .and_then(crate::view::energy_glow);
        let scale = Vec3::from_array(look.scale());
        commands.entity(entity).insert(Visibility::Inherited).with_children(|parent| {
            parent.spawn((
                Mesh3d(art.primitive(Shape::Shard)),
                MeshMaterial3d(art.paint(tint.unwrap_or(look.paint()))),
                Transform::from_scale(scale),
                NotShadowCaster,
            ));
            if let Some(tint) = tint {
                parent.spawn((
                    Mesh3d(art.primitive(Shape::Shard)),
                    MeshMaterial3d(art.paint(Paint::White)),
                    Transform::from_scale(scale * Vec3::new(0.5, 0.5, 1.35)),
                    NotShadowCaster,
                ));
                for turn in [0.0, std::f32::consts::FRAC_PI_2] {
                    parent.spawn((
                        Mesh3d(art.primitive(Shape::Cube)),
                        MeshMaterial3d(art.paint(tint)),
                        Transform::from_rotation(Quat::from_rotation_z(turn + std::f32::consts::FRAC_PI_4)).with_scale(scale * Vec3::new(1.9, 0.12, 0.3)),
                        NotShadowCaster,
                    ));
                }
            }
        });
        if let Some(tint) = tint {
            commands.entity(entity).insert(BoltTint(tint));
        }
    }
}

/// The colour a plasma bolt burns in (its gun's accent), for its trail.
#[derive(Component, Clone, Copy)]
pub(crate) struct BoltTint(pub Paint);

/// Where tinted bolts were over the last two frames, so the blast where one lands can burn in
/// its colour (the sim's explosion carries no colour).
#[derive(Resource, Default)]
pub(crate) struct RecentBolts {
    now: Vec<(Vec3, f32, Paint)>,
    before: Vec<(Vec3, f32, Paint)>,
}

impl RecentBolts {
    /// The colour of the bolt that most likely just burst at `at`.
    pub(crate) fn tint_at(&self, at: Vec3) -> Option<Paint> {
        self.now
            .iter()
            .chain(&self.before)
            .filter(|(pos, speed, _)| pos.distance(at) < speed * 0.1 + 1.5)
            .min_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at)))
            .map(|(_, _, paint)| *paint)
    }
}

fn remember_bolts(
    mut recent: ResMut<RecentBolts>,
    mut bolts: Query<(&Transform, &Projectile, &BoltTint, &mut Visibility)>,
    camera: Query<&GlobalTransform, With<crate::view::WorldCamera>>,
) {
    let eye = camera.single().map_or(Vec3::splat(f32::MAX), |c| c.translation());
    let recent = &mut *recent;
    std::mem::swap(&mut recent.now, &mut recent.before);
    recent.now.clear();
    for (transform, shot, tint, mut visibility) in &mut bolts {
        recent.now.push((transform.translation, shot.velocity.length(), tint.0));
        // A bolt leaves from the eye: hidden until it is clear of the camera, or it fills the view.
        let shown = if transform.translation.distance(eye) < 1.5 { Visibility::Hidden } else { Visibility::Inherited };
        visibility.set_if_neq(shown);
    }
}

/// The turning blades of a killstreak helicopter.
#[derive(Component)]
struct Rotor;

fn spin_rotors(time: Res<Time>, mut rotors: Query<&mut Transform, With<Rotor>>) {
    for mut rotor in &mut rotors {
        rotor.rotate_local_y(time.delta_secs() * 24.0);
    }
}

fn spin_knives(time: Res<Time>, mut knives: Query<&mut Transform, With<SpinningKnife>>) {
    for mut knife in &mut knives {
        knife.rotate_local_x(time.delta_secs() * 36.0);
    }
}

fn track_motion(time: Res<Time>, mut roots: Query<(&Transform, &mut Motion, Option<&Enemy>, Option<&Structure>)>) {
    let dt = time.delta_secs().max(1e-4);
    for (transform, mut motion, enemy, structure) in &mut roots {
        let moved = (transform.translation - motion.last).xz().length();
        motion.last = transform.translation;
        motion.phase += moved / (motion.stride.max(0.05) * 9.0);
        motion.kick = (motion.kick - dt * 5.0).max(0.0);
        let counter = enemy.map(|e| e.attacks).or(structure.map(|s| s.shots)).unwrap_or(0);
        if counter != motion.counter {
            motion.counter = counter;
            motion.kick = 1.0;
        }
    }
}

/// Each leg group swings as a unit: forward and up, then back along the ground.
fn animate_legs(roots: Query<&Motion>, mut legs: Query<(&ChildOf, &LegGroup, &mut Transform)>) {
    for (child_of, group, mut transform) in &mut legs {
        let Ok(motion) = roots.get(child_of.parent()) else { continue };
        let cycle = motion.phase * std::f32::consts::TAU + group.0 as f32 * std::f32::consts::PI;
        let target = Vec3::new(0.0, cycle.cos().max(0.0) * motion.stride * 0.6, cycle.sin() * motion.stride);
        if transform.translation.distance_squared(target) > 1e-6 {
            transform.translation = target;
        }
    }
}

fn animate_parts(time: Res<Time>, roots: Query<&Motion>, mut parts: Query<(&ChildOf, &AnimPart, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (child_of, part, mut transform) in &mut parts {
        match part.anim {
            Anim::Spin { speed } => transform.rotation = part.base.rotation * Quat::from_rotation_y(t * speed),
            Anim::Pulse => transform.scale = part.base.scale * (1.0 + 0.14 * (t * 4.0).sin()),
            Anim::Bob => transform.translation.y = part.base.translation.y + (t * 2.0).sin() * 0.12,
            Anim::Recoil => {
                let kick = roots.get(child_of.parent()).map_or(0.0, |motion| motion.kick);
                // At rest most of the time: leave the transform alone (no re-propagation).
                let target = part.base.translation + Vec3::Z * 0.22 * kick;
                if transform.translation != target {
                    transform.translation = target;
                }
            }
            Anim::None | Anim::Leg { .. } | Anim::Mag | Anim::Slide => {}
        }
    }
}

/// Deposits visibly shrink as they are mined out.
fn size_ore(mut ores: Query<(&OreNode, &mut Transform), Changed<OreNode>>) {
    for (node, mut transform) in &mut ores {
        let left = (node.amount / node.max.max(1e-3)).clamp(0.0, 1.0);
        transform.scale = Vec3::splat(0.45 + 0.55 * left);
    }
}
