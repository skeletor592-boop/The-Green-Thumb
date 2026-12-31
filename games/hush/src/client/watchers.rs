//! What is seen at the edge of the light, and is not there when one looks.
//!
//! None of it can hurt anyone, and none of it is in the rules: it is only ever on this
//! machine. The eyes of what is really there shine from as far off, so there is no telling.

use super::{
    Play,
    actors::{Bit, Bits},
    eye::Eye,
    options::{Options, Set},
    scene::v3,
};
use crate::{
    sim::{Game, foe::State, map::{ahead, toward, turn}},
    sound::cues::{Far, Voice, voice},
};
use bevy::prelude::*;
use oz_core::rng::Rng;

#[derive(Resource)]
pub struct Dread {
    /// How far the lamp has sunk, nought to one.
    pub dip: f32,
    /// Something to be heard, and where.
    pub said: Option<(Far, Vec2)>,
    rng: Rng,
    /// Until the next of them, and until the lamp next sinks.
    next: f32,
    sink: f32,
    /// For how long yet the lamp is down.
    down: f32,
    here: Option<Watcher>,
}

struct Watcher {
    at: Vec2,
    high: f32,
    left: f32,
    age: f32,
    looked: f32,
}

impl Default for Dread {
    fn default() -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |t| t.as_nanos() as u64);
        Self { dip: 0.0, said: None, rng: Rng::new(seed), next: if std::env::var("HUSH_SHOW").is_ok_and(|s| s.starts_with("eyes")) { 0.5 } else { 45.0 }, sink: 100.0, down: 0.0, here: None }
    }
}

/// Two small lights, side by side, looking this way. They blink.
fn eyes(bits: &mut Bits, eye: &Eye, at: Vec3, bright: f32, (now, dt): (f32, f32), who: f32) {
    if (now * 0.31 + who).fract() < 0.03 || bright < 0.03 {
        return;
    }
    let far = eye.at.distance(at);
    let side = (at - eye.at).cross(Vec3::Y).normalize_or(Vec3::X) * (0.030 + far * 0.0060);
    let c = [0.95, 0.78, 0.46].map(|c| c * bright);
    for s in [-1.0, 1.0] {
        bits.push(Bit { at: at + side * s, life: dt * 1.8, size: 0.020 + far * 0.0090, color: c, ..Bit::default() });
    }
}

/// Somewhere in sight, off to one side of where one is looking, and so far off.
fn somewhere(g: &Game, rng: &mut Rng, yaw: f32, far: (f32, f32)) -> Option<Vec2> {
    (0..20).find_map(|_| {
        let off = rng.range(0.22, 0.75) * if rng.chance(0.5) { 1.0 } else { -1.0 };
        let at = g.body.at + ahead(yaw + off) * rng.range(far.0, far.1);
        (g.floor.tile_at(at).walks() && g.floor.sees(g.body.at, at)).then_some(at)
    })
}

pub fn watch(time: Res<Time>, play: Res<Play>, o: Res<Options>, eye: Res<Eye>, mut dread: ResMut<Dread>, mut bits: ResMut<Bits>) {
    let d = &mut *dread;
    let (dt, now) = (time.delta_secs(), time.elapsed_secs());
    let want = if d.down > 0.0 { 1.0 } else { 0.0 };
    d.dip += (want - d.dip) * (1.0 - (-if d.down > 0.0 { 9.0 } else { 4.0 } * dt).exp());
    d.down -= dt;
    let Some(g) = play.game.as_ref().filter(|g| !g.paused() && !g.in_town() && g.dying.is_none() && g.down.is_none()) else {
        (d.here, d.down) = (None, 0.0);
        return;
    };
    // What is really there. Past the lamp only its eyes are.
    let me = g.body.at;
    for f in &g.foes {
        let far = f.at.distance(me);
        if !(10.0..24.0).contains(&far) || !f.shows() || !f.alive() || f.stone || f.kind.is_lord() || matches!(f.state, State::Under { .. }) {
            continue;
        }
        let to = toward(me - f.at);
        if turn(f.yaw, to).abs() > 0.8 || !matches!(voice(f.kind).0, Voice::Man | Voice::Wet | Voice::Beast | Voice::Child | Voice::Robe | Voice::Shade) || !g.floor.sees(me, f.at) {
            continue;
        }
        let k = ((far - 10.0) / 4.0).clamp(0.0, 1.0) * if f.awake() { 1.0 } else { 0.45 };
        eyes(&mut bits, &eye, v3(f.at + ahead(f.yaw) * f.wide() * 0.5, f.tall() * 0.88), k, (now, dt), f.id as f32 * 0.37);
    }
    // And what is not.
    let fright = o.n(Set::Fright);
    let quiet = g.lord.is_none() && g.body.since_hurt > 8.0 && !g.foes.iter().any(|f| f.alive() && f.awake() && !f.tame && f.at.distance(me) < 15.0);
    if fright == 0 || !quiet {
        d.here = None;
        return;
    }
    let often = if fright == 2 { 1.0 } else { 0.5 };
    d.next -= dt * often;
    d.sink -= dt * often;
    if d.sink <= 0.0 && o.on(Set::Flash) && g.save.lamp {
        // The lamp sinks. Something has been waiting for that.
        d.sink = d.rng.range(110.0, 230.0);
        d.down = d.rng.range(0.9, 1.7);
        d.said = Some((Far::Behind, me - ahead(eye.yaw) * 3.0));
        if fright == 2 && let Some(at) = somewhere(g, &mut d.rng, eye.yaw, (4.0, 6.5)) {
            d.here = Some(Watcher { at, high: d.rng.range(1.9, 2.35), left: d.down * 0.85, age: 0.0, looked: -9.0 });
        }
    } else if d.next <= 0.0 && d.here.is_none() {
        d.next = d.rng.range(35.0, 95.0);
        if let Some(at) = somewhere(g, &mut d.rng, eye.yaw, (10.0, 17.0)) {
            d.here = Some(Watcher { at, high: d.rng.range(1.2, 2.3), left: d.rng.range(4.0, 9.0), age: 0.0, looked: 0.0 });
        }
    }
    if let Some(w) = &mut d.here {
        w.age += dt;
        w.left -= dt;
        let to = v3(w.at, w.high) - eye.at;
        if (eye.turn * Vec3::NEG_Z).dot(to.normalize_or_zero()) > 0.985 {
            w.looked += dt;
        }
        let caught = w.looked > 0.55 || w.at.distance(me) < 7.0 && w.looked >= 0.0;
        if caught || w.left <= 0.0 || !g.floor.sees(me, w.at) {
            if caught {
                d.said = Some((Far::Whisper, w.at));
            }
            d.here = None;
        } else {
            eyes(&mut bits, &eye, v3(w.at, w.high + (now * 0.9).sin() * 0.02), (w.age * 1.4).min(1.0), (now, dt), 0.5);
        }
    }
}
