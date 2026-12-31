//! Bots that fly.
//!
//! Gunships and scouts circle an objective and shoot at what they see there, the transport
//! carries people out to one and comes back for more, and the jet makes runs: in from far
//! out with its nose on something, a burst and a bomb, then away and round again.

use super::{
    air::{Air, STALL, skyline},
    crew::{Pilot, wrap, yaw_pitch},
    vehicle::{Kind, Vehicle, ahead},
};
use crate::{
    player::{PlayerInput, buttons},
    state::{MatchState, SimRng},
};
use bevy::prelude::*;
use oz_core::{collide::StaticWorld, worldgen::World as GameMap};
use std::f32::consts::TAU;

/// Somewhere near `p` that something this wide can set down.
pub(super) fn landing(map: &GameMap, statics: &StaticWorld, p: Vec2, span: f32) -> Option<Vec3> {
    let fits = |q: Vec2| {
        let y = map.height(q.x, q.y);
        let level = (0..8).all(|k| {
            let e = q + Vec2::from_angle(k as f32 * TAU / 8.0) * 3.5;
            (map.height(e.x, e.y) - y).abs() < 1.1
        });
        level && y > map.water + 0.3 && map.in_bounds(q.x, q.y) && skyline(map, statics, q) < y + 0.6 && !statics.blocked(q.x, q.y, y + 1.3, 6.0, span + 0.6)
    };
    (0..9).flat_map(|r| (0..12).map(move |k| p + Vec2::from_angle(k as f32 * TAU / 12.0 + r as f32 * 0.2) * (r as f32 * 6.0))).find(|q| fits(*q)).map(|q| Vec3::new(q.x, map.height(q.x, q.y), q.y))
}

/// The highest thing on the way.
fn way_ahead(map: &GameMap, statics: &StaticWorld, from: Vec3, going: Vec3, secs: f32) -> f32 {
    // (No further apart than a tower block is wide.)
    let n = ((going.xz().length() * secs / 11.0).ceil() as usize).clamp(5, 24);
    (0..=n).map(|k| skyline(map, statics, from.xz() + going.xz() * secs * k as f32 / n as f32)).fold(f32::MIN, f32::max)
}

/// Works the stick of an aircraft. `on`: what the pilot's guns are being pointed at (their
/// view is on it already).
#[allow(clippy::too_many_arguments)]
pub(super) fn fly((map, statics): (&GameMap, &StaticWorld), v: &Vehicle, team: u8, input: &mut PlayerInput, pilot: &mut Pilot, state: &MatchState, rng: &mut SimRng, on: Option<Vec3>, now: f32, dt: f32) {
    let spec = v.spec();
    let Some(air) = spec.air else { return };
    let points = &state.obj.points;
    pilot.waited += dt;
    let room = v.free_seat(0).is_some();
    let patience = match v.kind {
        Kind::Transport => 14.0,
        Kind::Gunship | Kind::Scout => 5.0,
        _ => 0.5,
    };
    if !v.aloft && room && pilot.waited < patience {
        return;
    }
    pilot.think -= dt;
    let ours = |i: usize| points.get(i).is_some_and(|p| p.owner == team && !p.contested);
    if pilot.think <= 0.0 {
        pilot.think = rng.0.range(4.0, 7.0);
        if pilot.goal.is_none_or(|g| ours(g) && (0..points.len()).any(|i| !ours(i))) {
            let score = |i: usize| points[i].at.xz().distance(v.pos.xz()) - crate::objective::drawn_to(i, points.len(), v.id as u8, now) + if (v.id as usize + i).is_multiple_of(3) { 0.0 } else { 50.0 } + if ours(i) { 500.0 } else { 0.0 };
            pilot.goal = (0..points.len()).min_by(|a, b| score(*a).total_cmp(&score(*b)));
            pilot.spot = None;
        }
    }
    let Some(goal) = pilot.goal.and_then(|g| points.get(g)) else { return };
    if air.jet {
        return run((map, statics), v, input, pilot, goal.at, goal.owner != team, on, dt);
    }

    let step = 2.2 * dt;
    let look = |input: &mut PlayerInput, yaw: f32, pitch: f32| {
        input.yaw = (input.yaw + wrap(yaw - input.yaw).clamp(-step, step)).rem_euclid(TAU);
        input.pitch += (pitch - input.pitch).clamp(-step, step);
    };
    let here = v.pos;
    let (to, height) = if v.kind == Kind::Transport {
        // Out with people, home for more.
        let riders = v.seats.iter().zip(spec.seats).filter(|(s, seat)| **s != super::vehicle::EMPTY && seat.gun == super::vehicle::Gun::Own).count();
        let spot = match pilot.spot {
            Some(spot) => spot,
            None => {
                let home = v.home.map_or(here, |h| h.0);
                let spot = if riders > 0 { landing(map, statics, goal.at.xz(), air.span).unwrap_or(goal.at + Vec3::Y * 5.0) } else { home };
                pilot.spot = Some(spot);
                pilot.waited = 0.0;
                spot
            }
        };
        let left = spot.xz().distance(here.xz());
        if left < 3.5 {
            // Down, a few seconds with the doors open, and off again.
            if !v.aloft {
                let home = v.home.is_some_and(|h| h.0.distance(here) < 12.0);
                if riders > 0 && home || !home && (riders == 0 && pilot.waited > 4.0 || pilot.waited > 14.0) {
                    pilot.spot = None;
                    input.buttons |= buttons::JUMP;
                }
                return;
            }
            pilot.waited = 0.0;
            input.movement = nudge(v, &air, (spot - here).xz() * 0.8);
            input.buttons |= buttons::SPRINT;
            look(input, v.yaw, 0.0);
            return;
        }
        look(input, yaw_pitch((spot - here).normalize_or_zero()).0, -0.05);
        // (Slowing down in good time.)
        (((spot - here).xz()).normalize_or_zero() * (left * 0.42).clamp(1.2, spec.speed), 20.0)
    } else {
        // Round and round it, nose on what there is to shoot at.
        let away = (here - goal.at).xz();
        let ring = if v.kind == Kind::Gunship { 58.0 } else { 46.0 };
        let turn = if v.id.is_multiple_of(2) { 1.0 } else { -1.0 };
        let out = away.normalize_or(Vec2::X);
        let to = if away.length() > ring + 40.0 {
            -out * spec.speed
        } else {
            (out.perp() * turn - out * ((away.length() - ring) / 14.0).clamp(-1.0, 1.0)).normalize_or_zero() * spec.speed * if on.is_some() { 0.4 } else { 0.55 }
        };
        if on.is_none() {
            let face = if away.length() > ring + 40.0 { -away } else { to * 0.6 - out * 12.0 };
            look(input, (-face.x).atan2(-face.y), -0.12);
        }
        (to, if v.kind == Kind::Gunship { 24.0 } else { 17.0 } + (now * 0.3 + f32::from(v.id)).sin() * 3.0)
    };
    // Over whatever is in the way.
    let going = Vec3::new(to.x, 0.0, to.y) * 0.6 + v.vel * 0.6;
    let wanted = way_ahead(map, statics, here, going, 2.4) + height;
    let short = wanted - here.y;
    if short > 1.5 {
        input.buttons |= buttons::JUMP;
    } else if short < -5.0 {
        input.buttons |= buttons::SPRINT;
    }
    // Too low to go anywhere yet.
    let hold = if short > height * 0.75 && v.aloft { 0.12 } else { 1.0 };
    input.movement = nudge(v, &air, to * hold);
}

/// The stick for going this way (metres a second across the ground).
fn nudge(v: &Vehicle, air: &Air, to: Vec2) -> Vec2 {
    let fore = ahead(v.yaw).xz();
    let right = Vec2::new(v.yaw.cos(), -v.yaw.sin());
    let (f, s) = (to.dot(fore), to.dot(right));
    Vec2::new(s / air.slide, f / if f > 0.0 { v.spec().speed } else { v.spec().reverse.max(1.0) }).clamp(Vec2::NEG_ONE, Vec2::ONE)
}

/// The jet's way of doing things.
#[allow(clippy::too_many_arguments)]
fn run((map, statics): (&GameMap, &StaticWorld), v: &Vehicle, input: &mut PlayerInput, pilot: &mut Pilot, goal: Vec3, enemy: bool, on: Option<Vec3>, dt: f32) {
    let here = v.pos;
    let fire = input.buttons & buttons::FIRE;
    input.buttons = 0;
    input.movement = Vec2::Y;
    let step = 2.4 * dt;
    let mut look = |yaw: f32, pitch: f32| {
        input.yaw = (input.yaw + wrap(yaw - input.yaw).clamp(-step, step)).rem_euclid(TAU);
        input.pitch += (pitch - input.pitch).clamp(-step, step);
    };
    // What is ahead, and what will be once it has come round to where it is going: a turn
    // over a city has towers inside it.
    let bound = if pilot.away { pilot.spot.unwrap_or(goal) } else { on.unwrap_or(goal) };
    let toward = (bound - here).with_y(0.0).normalize_or_zero() * v.speed;
    let round = (toward + v.vel).normalize_or(v.vel.normalize_or_zero()) * v.speed;
    let clear = here.y - [(v.vel, 2.8), (toward, 2.0), (round, 2.0)].into_iter().map(|(way, secs)| way_ahead(map, statics, here, way, secs)).fold(f32::MIN, f32::max);
    if v.speed < STALL {
        // Straight up off the pad, then away.
        look(v.yaw, 0.12);
        input.buttons |= buttons::JUMP;
        if clear < 12.0 {
            input.movement = Vec2::ZERO;
        }
        return;
    }
    // (Level with its height, a touch up when low, down when high.)
    let level = |high: f32| ((high - clear) * 0.02).clamp(-0.3, 0.55);
    let target = on.unwrap_or(goal);
    let flat = (target - here).xz().length();
    if pilot.away {
        // Out to where there is room to turn, on the side of the middle of the map.
        let out = pilot.spot.unwrap_or(here);
        look(yaw_pitch((out - here).normalize_or_zero()).0, level(42.0));
        if (out - here).xz().length() < 45.0 || flat > 230.0 {
            pilot.away = false;
        }
    } else {
        let bearing = yaw_pitch((target - here).normalize_or_zero());
        // Nose down only once it is lined up and near.
        let lined = wrap(bearing.0 - v.yaw).abs() < 0.2;
        if on.is_none() || !lined || flat > 190.0 {
            look(bearing.0, if flat < 170.0 && lined && enemy { bearing.1.max(level(26.0)) } else { level(38.0) });
        } else {
            // (The gunner's half has the view on it.)
            input.buttons |= fire;
        }
        // A bomb where it will land: how long it falls, times how fast it goes in.
        let fall = (2.0 * (here.y - target.y).max(1.0) / super::vehicle::BOMB_DROP).sqrt();
        if enemy && wrap(bearing.0 - v.yaw).abs() < 0.12 && (flat - v.speed * fall).abs() < 9.0 {
            input.buttons |= buttons::GEAR;
        }
        if flat < 48.0 {
            pilot.away = true;
            let mut dir = ahead(v.yaw).xz();
            for k in 0..8 {
                let turn = (k as f32 * 0.5).ceil() * if k % 2 == 0 { 0.7 } else { -0.7 };
                let d = Vec2::from_angle(turn).rotate(ahead(v.yaw).xz());
                if (here.xz() + d * 190.0).abs().max_element() < map.recipe.half_extent - 30.0 {
                    dir = d;
                    break;
                }
            }
            pilot.spot = Some(here + Vec3::new(dir.x, 0.0, dir.y) * 190.0);
        }
    }
    // Never into the ground, whatever there is to shoot at.
    let dive = -v.vel.y.min(0.0) * 1.3;
    if clear < 9.0 + dive {
        input.pitch = (input.pitch + step * 2.0).min(0.7);
        input.buttons &= !buttons::FIRE;
    }
}
