//! Turning a stick's raw position into something that feels right.

use bevy::prelude::*;

/// A stick pushed this far counts as pushed all the way: few pads reach 1.0 in every direction.
pub const RIM: f32 = 0.95;

/// How a push turns into speed. All of them end at the same full speed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Curve {
    /// Speed is the push itself.
    Linear,
    /// Gentle in the middle: the usual shooter curve.
    Squared,
    /// Finer still in the middle, then steeper: small corrections and quick turns both.
    #[default]
    Dynamic,
}

impl Curve {
    pub fn at(self, push: f32) -> f32 {
        match self {
            Curve::Linear => push,
            Curve::Squared => push * push,
            Curve::Dynamic => push * (0.6 * push + 0.4 * push * push * push),
        }
    }
}

/// Direction and push with the dead middle and the unreachable rim taken out: 0 at the
/// deadzone's edge, 1 at the rim, the same in every direction.
pub fn shape(raw: Vec2, deadzone: f32) -> Vec2 {
    let length = raw.length();
    if length <= deadzone || length <= 1e-4 {
        return Vec2::ZERO;
    }
    raw / length * ((length - deadzone) / (RIM - deadzone).max(0.05)).min(1.0)
}

/// A look stick. Held hard over for a moment it turns faster, so turning round is quick
/// without making aiming twitchy.
#[derive(Clone, Debug)]
pub struct LookStick {
    pub deadzone: f32,
    pub curve: Curve,
    /// Radians a second at full push.
    pub speed: f32,
    /// Extra share of speed once the stick has been at the edge for a while (0 = off).
    pub boost: f32,
    edge: f32,
}

impl Default for LookStick {
    fn default() -> Self {
        Self { deadzone: 0.1, curve: Curve::Dynamic, speed: 3.4, boost: 0.45, edge: 0.0 }
    }
}

/// Seconds at the edge before the boost begins, and how long it takes to build.
const EDGE_WAIT: f32 = 0.12;
const EDGE_BUILD: f32 = 0.25;

impl LookStick {
    /// Yaw and pitch for this frame, in radians: right and down are positive, as with a mouse.
    pub fn turn(&mut self, raw: Vec2, scale: f32, dt: f32) -> Vec2 {
        let push = shape(raw, self.deadzone);
        let length = push.length();
        if length < 1e-4 {
            self.edge = 0.0;
            return Vec2::ZERO;
        }
        self.edge = if length > 0.93 && push.x.abs() > 0.7 { self.edge + dt } else { 0.0 };
        let boost = 1.0 + self.boost * ((self.edge - EDGE_WAIT) / EDGE_BUILD).clamp(0.0, 1.0);
        let turn = push / length * self.curve.at(length) * self.speed * scale * dt;
        Vec2::new(turn.x * boost, -turn.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_is_dead_and_the_rim_is_full_in_every_direction() {
        for step in 0..32 {
            let way = Vec2::from_angle(step as f32 * std::f32::consts::TAU / 32.0);
            assert_eq!(shape(way * 0.1, 0.12), Vec2::ZERO);
            assert!((shape(way * 0.96, 0.12).length() - 1.0).abs() < 1e-4);
            // Just outside the middle it starts from nothing, with no jump.
            assert!(shape(way * 0.125, 0.12).length() < 0.02);
        }
    }

    #[test]
    fn curves_meet_at_the_ends_and_only_ever_rise() {
        for curve in [Curve::Linear, Curve::Squared, Curve::Dynamic] {
            assert_eq!(curve.at(0.0), 0.0);
            assert!((curve.at(1.0) - 1.0).abs() < 1e-6);
            assert!((1..=50).all(|i| curve.at(i as f32 / 50.0) > curve.at((i - 1) as f32 / 50.0)));
        }
    }

    #[test]
    fn holding_the_edge_turns_faster_and_letting_go_resets_it() {
        let mut stick = LookStick::default();
        let dt = 1.0 / 60.0;
        let first = stick.turn(Vec2::X, 1.0, dt).x;
        let mut later = 0.0;
        for _ in 0..40 {
            later = stick.turn(Vec2::X, 1.0, dt).x;
        }
        assert!(later > first * 1.4, "{first} then {later}");
        stick.turn(Vec2::ZERO, 1.0, dt);
        assert!((stick.turn(Vec2::X, 1.0, dt).x - first).abs() < 1e-6);
        // Up on the stick looks up: pitch falls, as moving a mouse away does.
        assert!(stick.turn(Vec2::Y, 1.0, dt).y < 0.0);
    }
}
