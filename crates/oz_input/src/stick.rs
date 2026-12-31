//! Turning raw stick positions into something pleasant to steer with.

use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    /// Movement below this is ignored (worn sticks drift).
    pub deadzone: f32,
    /// Full deflection is reached this far out (many pads never report a full 1.0).
    pub outer: f32,
    /// 0 = straight, 1 = cubic: how gentle the middle is.
    pub curve: f32,
}

impl Default for Tuning {
    fn default() -> Self {
        Self { deadzone: 0.12, outer: 0.96, curve: 0.35 }
    }
}

/// Round deadzone, rescaled so motion starts from nothing at its edge, then the curve.
pub fn shape(raw: Vec2, tuning: Tuning) -> Vec2 {
    let length = raw.length();
    if length <= tuning.deadzone {
        return Vec2::ZERO;
    }
    let t = ((length - tuning.deadzone) / (tuning.outer - tuning.deadzone).max(0.05)).min(1.0);
    raw / length * (t * (1.0 - tuning.curve) + t * t * t * tuning.curve)
}

/// [`shape`] with only a deadzone.
pub fn deadzone(raw: Vec2, deadzone: f32) -> Vec2 {
    shape(raw, Tuning { deadzone, outer: 1.0, curve: 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sticks_are_smooth_at_both_ends() {
        let t = Tuning::default();
        assert_eq!(shape(Vec2::new(0.08, 0.08), t), Vec2::ZERO);
        assert!(shape(Vec2::new(0.13, 0.0), t).x < 0.02, "no jump at the edge of the deadzone");
        assert!((shape(Vec2::new(0.0, -0.97), t).y + 1.0).abs() < 1e-5);
        assert!(shape(Vec2::splat(1.0), t).length() < 1.0001, "corners are no faster");
    }
}
