//! Sparks, dust, confetti, trails and weather.

use crate::{
    marbles::TRAILS,
    race::{Racer, Racing, Rig},
    save::Settings,
    stage::{Kit, Stage},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use oz_core::rng::Rng;
use std::{collections::HashMap, f32::consts::TAU};

#[derive(Clone, Copy, PartialEq)]
enum Look {
    /// Shines.
    Spark,
    /// A soft puff that grows.
    Smoke,
    /// A tumbling scrap.
    Paper,
    Ring,
    Bubble,
    /// A line of air, still in the world and drawn out along the way.
    Streak,
}

#[derive(Clone, Copy)]
struct Bit {
    look: Look,
    pos: Vec3,
    vel: Vec3,
    color: Vec3,
    size: f32,
    life: f32,
    fall: f32,
}

/// Ask for effects here.
#[derive(Resource)]
pub struct Sparks {
    queue: Vec<Bit>,
    rng: Rng,
    owed: f32,
}

impl Default for Sparks {
    fn default() -> Self {
        Self { queue: Vec::new(), rng: Rng::new(4), owed: 0.0 }
    }
}

impl Sparks {
    fn way(&mut self) -> Vec3 {
        let y = self.rng.range(-1.0, 1.0);
        let a = self.rng.unit() * TAU;
        let r = (1.0 - y * y).sqrt();
        Vec3::new(a.cos() * r, y, a.sin() * r)
    }

    pub fn burst(&mut self, pos: Vec3, color: Vec3, count: usize, speed: f32) {
        for _ in 0..count {
            let way = self.way();
            let bit = Bit { look: Look::Spark, pos, vel: (way + Vec3::Y * 0.4) * speed * self.rng.range(0.3, 1.0), color, size: self.rng.range(0.04, 0.12), life: self.rng.range(0.3, 0.8), fall: 9.0 };
            self.queue.push(bit);
        }
    }

    pub fn puff(&mut self, pos: Vec3, color: Vec3, count: usize, speed: f32) {
        for _ in 0..count {
            let way = self.way();
            let bit = Bit { look: Look::Smoke, pos, vel: way * Vec3::new(1.0, 0.35, 1.0) * speed * self.rng.range(0.3, 1.0), color, size: self.rng.range(0.15, 0.40), life: self.rng.range(0.35, 0.8), fall: -0.6 };
            self.queue.push(bit);
        }
    }

    /// Kicked up off a floor and out along it.
    pub fn dust(&mut self, pos: Vec3, up: Vec3, count: usize, speed: f32) {
        for _ in 0..count {
            let way = self.way().reject_from(up).normalize_or(Vec3::X);
            let bit = Bit { look: Look::Smoke, pos, vel: (way + up * 0.3) * speed * self.rng.range(0.5, 1.0), color: Vec3::splat(0.9), size: self.rng.range(0.10, 0.26), life: self.rng.range(0.3, 0.6), fall: -0.4 };
            self.queue.push(bit);
        }
    }

    /// Lines of air ahead of something fast, well clear of the way itself.
    pub fn rush(&mut self, pos: Vec3, vel: Vec3, k: f32, dt: f32) {
        self.owed += k * 42.0 * dt;
        let way = vel.normalize_or(Vec3::NEG_Z);
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            let out = self.way().reject_from(way).normalize_or(Vec3::Y);
            let out = Vec3::new(out.x, out.y.abs() * 0.8, out.z) * self.rng.range(3.2, 6.0);
            let ahead = self.rng.range(8.0, 20.0);
            // (Its fall is its length: it does not fall.)
            self.queue.push(Bit { look: Look::Streak, pos: pos + way * ahead + out, vel: way * 0.01, color: Vec3::ONE, size: 0.018, life: 0.5, fall: 1.2 + k * 2.6 });
        }
    }

    pub fn ring(&mut self, pos: Vec3, color: Vec3, count: usize) {
        self.queue.push(Bit { look: Look::Ring, pos, vel: Vec3::ZERO, color, size: 0.6, life: 0.45, fall: 0.0 });
        for i in 0..count {
            let a = i as f32 / count as f32 * TAU;
            let bit = Bit { look: Look::Spark, pos, vel: Vec3::new(a.cos(), 0.25, a.sin()) * 8.0, color, size: 0.08, life: 0.5, fall: 6.0 };
            self.queue.push(bit);
        }
    }

    pub fn confetti(&mut self, pos: Vec3, count: usize) {
        const COLORS: [Vec3; 6] = [Vec3::new(1.0, 0.2, 0.25), Vec3::new(1.0, 0.75, 0.1), Vec3::new(0.2, 0.9, 0.4), Vec3::new(0.2, 0.6, 1.0), Vec3::new(0.8, 0.35, 1.0), Vec3::new(1.0, 1.0, 1.0)];
        for i in 0..count {
            let way = self.way();
            let bit = Bit { look: Look::Paper, pos, vel: way * Vec3::new(5.0, 3.0, 5.0) * self.rng.range(0.4, 1.0) + Vec3::Y * self.rng.range(3.0, 8.0), color: COLORS[i % 6], size: self.rng.range(0.10, 0.20), life: self.rng.range(1.4, 2.8), fall: 5.0 };
            self.queue.push(bit);
        }
    }
}

#[derive(Component)]
struct Particle {
    bit: Bit,
    age: f32,
    spin: Vec3,
}

const MOST: usize = 520;

fn hatch(mut commands: Commands, picture: Res<crate::picture::Picture>, mut sparks: ResMut<Sparks>, mut kit: ResMut<Kit>, mut materials: ResMut<Assets<StandardMaterial>>, live: Query<(), With<Particle>>) {
    let room = ((MOST as f32 * picture.sparks) as usize).saturating_sub(live.iter().count());
    let keep = (picture.sparks * 4.0).ceil() as usize;
    let bits: Vec<Bit> = sparks.queue.drain(..).enumerate().filter(|(i, _)| i % 4 < keep).map(|(_, b)| b).take(room).collect();
    for bit in bits {
        // A few shades, not a material for every spark.
        let shade = (bit.color * 8.0).round() / 8.0;
        let (mesh, material) = match bit.look {
            Look::Spark => (kit.crumb.clone(), kit.glow(&mut materials, shade, 5.0)),
            Look::Smoke => (kit.rough_ball.clone(), kit.veil(&mut materials, shade, 0.22)),
            Look::Paper => (kit.cube.clone(), kit.glow(&mut materials, shade, 0.9)),
            Look::Ring => (kit.thin_torus.clone(), kit.glow(&mut materials, shade, 3.0)),
            Look::Streak => (kit.crumb.clone(), kit.veil(&mut materials, shade, 0.35)),
            Look::Bubble => (kit.rough_ball.clone(), kit.veil(&mut materials, shade, 0.3)),
        };
        let spin = Vec3::new(sparks.rng.range(-9.0, 9.0), sparks.rng.range(-9.0, 9.0), sparks.rng.range(-9.0, 9.0));
        commands.spawn((Particle { bit, age: 0.0, spin }, Mesh3d(mesh), MeshMaterial3d(material), Transform::from_translation(bit.pos).with_scale(Vec3::splat(0.001)), NotShadowCaster, NotShadowReceiver));
    }
}

fn drift(mut commands: Commands, time: Res<Time>, mut bits: Query<(Entity, &mut Particle, &mut Transform)>) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut p, mut at) in &mut bits {
        p.age += dt;
        let k = p.age / p.bit.life;
        if k >= 1.0 {
            commands.entity(e).despawn();
            continue;
        }
        let fall = if p.bit.look == Look::Streak { 0.0 } else { p.bit.fall };
        p.bit.vel.y -= fall * dt;
        let drag = if matches!(p.bit.look, Look::Paper | Look::Smoke | Look::Bubble) { 2.2 } else { 0.6 };
        p.bit.vel *= 1.0 - drag * dt;
        at.translation += p.bit.vel * dt;
        let size = p.bit.size;
        at.scale = match p.bit.look {
            // Drawn out along its flight.
            Look::Spark => {
                at.rotation = Quat::from_rotation_arc(Vec3::Y, p.bit.vel.normalize_or(Vec3::Y));
                let s = size * (1.0 - k);
                Vec3::new(s, s * (1.0 + p.bit.vel.length() * 0.35), s)
            }
            Look::Streak => {
                at.rotation = Quat::from_rotation_arc(Vec3::Y, p.bit.vel.normalize_or(Vec3::Y));
                let s = size * (k * 6.0).min(1.0) * (1.0 - k);
                Vec3::new(s, p.bit.fall, s)
            }
            Look::Smoke => Vec3::splat(size * (0.6 + 2.0 * k) * (1.0 - k)),
            Look::Bubble => Vec3::splat(size * (0.6 + 0.4 * k) * ((1.0 - k) * 8.0).min(1.0)),
            Look::Paper => {
                let turn = p.spin * dt;
                at.rotation = Quat::from_euler(EulerRot::XYZ, turn.x, turn.y, turn.z) * at.rotation;
                Vec3::new(size, size * 0.06, size * 0.7) * ((1.0 - k) * 5.0).min(1.0)
            }
            Look::Ring => {
                let s = size + k.sqrt() * 5.0;
                Vec3::new(s, s * (1.0 - k) * 0.6, s)
            }
        };
    }
}

// ---- Trails -------------------------------------------------------------------------------

#[derive(Component)]
struct Ribbon(Entity);

struct Wake {
    points: Vec<(Vec3, f32)>,
    cuts: u32,
    ribbon: Entity,
    mesh: Handle<Mesh>,
    owed: f32,
}

#[derive(Resource, Default)]
struct Wakes(HashMap<Entity, Wake>, Option<Handle<StandardMaterial>>);

fn hue(h: f32) -> Vec3 {
    let f = |n: f32| 0.5 + 0.5 * ((h + n) * TAU).cos();
    Vec3::new(f(0.0), f(0.667), f(0.333))
}

fn trails(
    mut commands: Commands,
    mut wakes: ResMut<Wakes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sparks: ResMut<Sparks>,
    settings: Res<Settings>,
    racers: Query<(Entity, &Racer, &Transform)>,
    ribbons: Query<(Entity, &Ribbon)>,
    time: Res<Time>,
) {
    let dt = time.delta_secs().min(0.05);
    let now = time.elapsed_secs();
    wakes.0.retain(|e, _| racers.contains(*e));
    for (e, ribbon) in &ribbons {
        if !racers.contains(ribbon.0) {
            commands.entity(e).despawn();
        }
    }
    let Wakes(wakes, material) = &mut *wakes;
    let material = material.get_or_insert_with(|| materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, alpha_mode: AlphaMode::Add, cull_mode: None, double_sided: true, fog_enabled: false, ..default() })).clone();
    for (e, racer, at) in &racers {
        let trail = if settings.show_trails { (racer.trail as usize).min(TRAILS.len() - 1) } else { 0 };
        let wake = wakes.entry(e).or_insert_with(|| {
            let mesh = meshes.add(empty());
            let ribbon = commands.spawn((Ribbon(e), Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), Transform::default(), NotShadowCaster, NotShadowReceiver, NoFrustumCulling)).id();
            Wake { points: Vec::new(), cuts: racer.run.cuts, ribbon, mesh, owed: 0.0 }
        });
        let _ = wake.ribbon;
        let pos = at.translation;
        let speed = racer.run.vel.length();
        if wake.cuts != racer.run.cuts || wake.points.first().is_some_and(|p| p.0.distance(pos) > 6.0) {
            wake.points.clear();
            wake.cuts = racer.run.cuts;
        }
        for p in &mut wake.points {
            p.1 += dt;
        }
        // (style: width, seconds, brightness, sparks per second)
        let (width, last, bright, rate) = match trail {
            0 => (0.0, 0.0, 0.0, 0.0),
            1 => (0.42, 0.42, 1.4, 0.0),
            2 => (0.22, 0.30, 1.6, 60.0),
            3 => (0.26, 0.40, 1.1, 50.0),
            4 => (0.20, 0.75, 4.0, 0.0),
            5 => (0.0, 0.0, 0.0, 26.0),
            6 => (0.0, 0.0, 0.0, 34.0),
            7 => (0.0, 0.0, 0.0, 24.0),
            8 => (0.30, 0.55, 1.2, 60.0),
            9 => (0.12, 0.35, 6.0, 20.0),
            10 => (0.46, 0.70, 2.0, 0.0),
            _ => (0.62, 0.60, 3.0, 70.0),
        };
        wake.points.retain(|p| p.1 < last);
        if width > 0.0 && wake.points.first().is_none_or(|p| p.0.distance(pos) > 0.12) {
            wake.points.insert(0, (pos, 0.0));
            wake.points.truncate(160);
        }
        let pace = ((speed - 4.0) / 14.0).clamp(0.0, 1.0);
        wake.owed += rate * pace * dt;
        while wake.owed >= 1.0 {
            wake.owed -= 1.0;
            let way = sparks.way();
            let from = pos + way * 0.35;
            let slow = racer.run.vel * 0.15;
            let life = sparks.rng.range(0.4, 0.9);
            let size = sparks.rng.range(0.05, 0.11);
            let bit = match trail {
                2 => Bit { look: Look::Spark, pos: from, vel: slow + way * 1.4 + Vec3::Y, color: Vec3::new(1.0, 0.40, 0.08), size, life, fall: -1.5 },
                3 => Bit { look: Look::Spark, pos: from, vel: slow + way, color: Vec3::new(0.6, 0.9, 1.0), size: size * 0.8, life, fall: 1.5 },
                5 => Bit { look: Look::Bubble, pos: from, vel: slow + way * 0.8, color: hue(sparks.rng.unit() * 0.3 + 0.5), size: size * 3.4, life: life * 1.6, fall: -1.2 },
                6 => Bit { look: Look::Paper, pos: from, vel: slow + way * 2.0 + Vec3::Y * 2.0, color: hue(sparks.rng.unit()), size: size * 1.6, life: life * 1.7, fall: 4.0 },
                7 => Bit { look: Look::Paper, pos: from, vel: slow + way * 1.5 + Vec3::Y, color: Vec3::new(0.9, 0.35 + sparks.rng.unit() * 0.4, 0.05), size: size * 2.2, life: life * 2.0, fall: 1.4 },
                9 => Bit { look: Look::Spark, pos: from, vel: way * 7.0, color: Vec3::new(0.6, 0.8, 1.0), size: size * 0.7, life: 0.18, fall: 0.0 },
                8 => Bit { look: Look::Spark, pos: from, vel: slow + way * 0.7, color: [Vec3::new(1.0, 0.9, 0.6), Vec3::new(0.8, 0.6, 1.0), Vec3::ONE][(life * 97.0) as usize % 3], size: size * 0.8, life: life * 1.6, fall: 0.3 },
                _ => Bit { look: Look::Spark, pos: from, vel: slow + way * 1.6, color: racer.color(), size, life, fall: 0.5 },
            };
            sparks.queue.push(bit);
        }
        let Some(mut mesh) = meshes.get_mut(&wake.mesh) else { continue };
        if wake.points.len() < 2 {
            if mesh.count_vertices() > 3 {
                *mesh = empty();
            }
            continue;
        }
        let (mut positions, mut colors, mut indices) = (Vec::new(), Vec::new(), Vec::new());
        let n = wake.points.len();
        for (i, (p, age)) in wake.points.iter().enumerate() {
            let ahead = if i == 0 { pos - wake.points[1].0 } else { wake.points[i - 1].0 - *p };
            let along = ahead.normalize_or(Vec3::NEG_Z);
            let side = along.cross(Vec3::Y).normalize_or(Vec3::X);
            let over = side.cross(along);
            let k = 1.0 - age / last;
            let mut p = if i == 0 { pos } else { *p };
            // It starts behind the marble, never over it.
            let clear = ((p.distance(pos) - 0.6) / 0.9).clamp(0.0, 1.0);
            if trail == 9 {
                let j = i as f32 * 2.3 + (now * 30.0).floor() * 1.7;
                p += (side * j.sin() + over * (j * 1.7).cos()) * 0.22 * (i > 0) as u8 as f32;
            }
            let color = match trail {
                2 => Vec3::new(1.0, 0.30, 0.04),
                3 => Vec3::new(0.35, 0.75, 1.0),
                8 => Vec3::new(0.65, 0.45, 1.0),
                9 => Vec3::new(0.45, 0.65, 1.0),
                10 => hue(age * 1.6 - now * 0.7),
                11 => Vec3::new(1.0, 0.75, 0.4).lerp(racer.color(), age / last),
                _ => racer.color(),
            } * bright * k * k * pace.max(0.05) * clear * 0.6;
            let w = width * (0.25 + 0.75 * k);
            // Two crossed ribbons, bright down the middle and nothing at the edges: a glow.
            for v in [side * w, Vec3::ZERO, -side * w, over * w, Vec3::ZERO, -over * w] {
                positions.push((p + v).to_array());
                let c = if v == Vec3::ZERO { color } else { Vec3::ZERO };
                colors.push([c.x, c.y, c.z, 1.0]);
            }
            if i + 1 < n {
                for a in [0, 1, 3, 4].map(|k| i as u32 * 6 + k) {
                    indices.extend([a, a + 1, a + 6, a + 1, a + 7, a + 6]);
                }
            }
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; positions.len()]);
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        mesh.insert_indices(Indices::U32(indices));
    }
}

fn empty() -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; 3]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 3]);
    mesh.insert_indices(Indices::U32(vec![0, 1, 2]));
    mesh
}

// ---- Weather ------------------------------------------------------------------------------

#[derive(Component)]
struct Fleck(Vec3, f32);

#[derive(Resource, Default)]
struct Weather(Option<(u8, usize)>);

/// Petals, rain, snow, embers or stardust in a box that travels with the camera.
fn weather(
    mut commands: Commands,
    mut now: ResMut<Weather>,
    stage: Res<Stage>,
    picture: Res<crate::picture::Picture>,
    time: Res<Time>,
    mut kit: ResMut<Kit>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    cameras: Query<(&Rig, &Transform), Without<Fleck>>,
    mut flecks: Query<(Entity, &Fleck, &mut Transform)>,
) {
    let world = stage.course.level.world;
    // (World 9 is no weather at all.)
    let want = if picture.flecks > 0 { world } else { 9 };
    if now.0 != Some((want, picture.flecks)) {
        now.0 = Some((want, picture.flecks));
        for (e, ..) in &flecks {
            commands.entity(e).despawn();
        }
        let count = if want == 9 { 0 } else { picture.flecks };
        let mut rng = Rng::new(7);
        let paint: [Handle<StandardMaterial>; 2] = match world {
            0 => [kit.glow(&mut materials, Vec3::new(1.0, 0.65, 0.75), 0.8), kit.glow(&mut materials, Vec3::new(1.0, 0.95, 0.8), 0.8)],
            1 => [kit.veil(&mut materials, Vec3::new(0.6, 0.8, 1.0), 0.18), kit.veil(&mut materials, Vec3::new(1.0, 0.6, 0.9), 0.14)],
            2 => [kit.glow(&mut materials, Vec3::new(0.95, 0.98, 1.0), 1.0), kit.glow(&mut materials, Vec3::new(0.8, 0.9, 1.0), 1.0)],
            3 => [kit.glow(&mut materials, Vec3::new(1.0, 0.38, 0.05), 6.0), kit.glow(&mut materials, Vec3::new(1.0, 0.65, 0.15), 6.0)],
            _ => [kit.glow(&mut materials, Vec3::new(0.7, 0.8, 1.0), 2.0), kit.glow(&mut materials, Vec3::new(1.0, 0.7, 1.0), 2.0)],
        };
        for i in 0..count {
            let home = Vec3::new(rng.unit(), rng.unit(), rng.unit());
            let mesh = if world == 0 { kit.cube.clone() } else { kit.crumb.clone() };
            commands.spawn((Fleck(home, rng.unit()), Mesh3d(mesh), MeshMaterial3d(paint[i % 2].clone()), Transform::from_scale(Vec3::splat(0.001)), NotShadowCaster, NotShadowReceiver));
        }
        return;
    }
    let Some((_, eye)) = cameras.iter().find(|(r, _)| r.seat == 0) else { return };
    let t = time.elapsed_secs();
    let (box_, wind, size) = match world {
        0 => (28.0, Vec3::new(1.3, -0.8, 0.5), Vec3::new(0.11, 0.012, 0.075)),
        1 => (24.0, Vec3::new(-1.5, -26.0, 0.0), Vec3::new(0.012, 0.55, 0.012)),
        2 => (26.0, Vec3::new(4.5, -2.2, 1.5), Vec3::splat(0.045)),
        3 => (30.0, Vec3::new(0.8, 1.9, 0.4), Vec3::splat(0.045)),
        _ => (34.0, Vec3::new(0.2, 0.1, 0.15), Vec3::splat(0.035)),
    };
    for (_, Fleck(home, k), mut at) in &mut flecks {
        let sway = Vec3::new((t * 0.9 + k * 40.0).sin(), (t * 0.7 + k * 60.0).cos() * 0.4, (t * 1.1 + k * 90.0).cos()) * if world == 1 { 0.0 } else { 0.7 };
        let free = *home * box_ + wind * t * (0.7 + 0.6 * k) + sway;
        // Wrapped into the box around the camera, which leaves each one hanging in the world.
        let rel = (free - eye.translation).map(|v| v.rem_euclid(box_)) - Vec3::splat(box_ * 0.5);
        at.translation = eye.translation + rel;
        let edge = (1.0 - rel.abs().max_element() / (box_ * 0.5)).clamp(0.0, 0.2) * 5.0;
        // Not in the player's eyes.
        let near = ((rel.length() - 1.5) / 2.5).clamp(0.0, 1.0);
        at.scale = size * (0.6 + 0.8 * k) * edge * near + Vec3::splat(1e-4);
        at.rotation = if world == 0 { Quat::from_euler(EulerRot::XYZ, t * (1.0 + k), t * 1.4 + k * 9.0, k * 7.0) } else { Quat::from_rotation_z(if world == 1 { -0.058 } else { 0.0 }) };
    }
}

/// A ring on the ground below a marble in the air: where it will come down.
#[derive(Component)]
struct Landing(Entity);

fn landing(
    mut commands: Commands,
    stage: Res<Stage>,
    settings: Res<Settings>,
    mut kit: ResMut<Kit>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    racers: Query<(Entity, &Racer, &Transform), Without<Landing>>,
    mut rings: Query<(Entity, &Landing, &mut Transform, &mut Visibility)>,
) {
    for (e, ring, mut at, mut seen) in &mut rings {
        let Ok((_, racer, body)) = racers.get(ring.0) else {
            commands.entity(e).despawn();
            continue;
        };
        let from = body.translation;
        let drop = if racer.run.on_ground || !settings.landing_ring { None } else { stage.course.ray(from, Vec3::NEG_Y, 40.0).filter(|d| *d > 0.75) };
        *seen = if drop.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if let Some(d) = drop {
            at.translation = from - Vec3::Y * (d - 0.06);
            let s = 1.0 + (d * 0.06).min(1.2);
            at.scale = Vec3::new(s, 0.25, s);
        }
    }
    for (e, racer, _) in &racers {
        if racer.seat.is_some() && !rings.iter().any(|(_, r, ..)| r.0 == e) {
            let paint = kit.glow(&mut materials, racer.color().lerp(Vec3::ONE, 0.5), 2.2);
            commands.spawn((Landing(e), Mesh3d(kit.torus.clone()), MeshMaterial3d(paint), Transform::default(), Visibility::Hidden, NotShadowCaster, NotShadowReceiver));
        }
    }
}

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sparks>().init_resource::<Wakes>().init_resource::<Weather>().add_systems(Update, (trails, hatch, drift, weather, landing).chain().after(Racing));
    }
}
