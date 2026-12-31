//! Moving through menus.

use bevy::prelude::*;

/// Menu navigation, valid for exactly one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiNav {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub accept: bool,
    pub back: bool,
    pub tab_prev: bool,
    pub tab_next: bool,
    /// Right mouse button: steps a value back, or leaves the screen.
    pub alt: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl UiNav {
    pub fn press(&mut self, direction: Direction) {
        match direction {
            Direction::Up => self.up = true,
            Direction::Down => self.down = true,
            Direction::Left => self.left = true,
            Direction::Right => self.right = true,
        }
    }
}

/// One step per push, then repeating while held. Wobble around the edge of a push, or rolling
/// from the D-pad onto the stick, is still the same push.
#[derive(Default)]
pub struct Repeater {
    held: Option<Direction>,
    /// Seconds until a held direction steps again.
    wait: f32,
}

const FIRST: f32 = 0.42;
const EVERY: f32 = 0.11;

impl Repeater {
    pub const DIRECTIONS: [Direction; 4] = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

    /// `digital`: D-pad or arrow keys, in [`Self::DIRECTIONS`] order.
    pub fn step(&mut self, digital: [bool; 4], stick: Vec2, dt: f32) -> Option<Direction> {
        let digital = digital.into_iter().position(|pressed| pressed).map(|index| Self::DIRECTIONS[index]);
        let strength = stick.abs().max_element();
        if digital.is_none() && strength <= 0.35 {
            self.held = None;
        }
        let direction = digital.or_else(|| {
            (strength >= 0.62).then(|| {
                if stick.y.abs() >= stick.x.abs() {
                    if stick.y > 0.0 { Direction::Up } else { Direction::Down }
                } else if stick.x < 0.0 {
                    Direction::Left
                } else {
                    Direction::Right
                }
            })
        });
        let next = direction?;
        if self.held == Some(next) {
            self.wait -= dt;
            if self.wait > 0.0 {
                return None;
            }
            self.wait = EVERY;
            return Some(next);
        }
        // Near a diagonal the stick has not made up its mind.
        if digital.is_none() && self.held.is_some() && (stick.x.abs() - stick.y.abs()).abs() < 0.12 {
            return None;
        }
        self.held = Some(next);
        self.wait = FIRST;
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_direction_steps_once_then_repeats() {
        let mut r = Repeater::default();
        let steps = |r: &mut Repeater, seconds: f32| (0..(seconds * 100.0) as i32).filter(|_| r.step([false; 4], Vec2::Y, 0.01).is_some()).count();
        assert_eq!(steps(&mut r, 0.4), 1);
        assert!((4..=6).contains(&steps(&mut r, 0.5)));
        assert_eq!(r.step([false; 4], Vec2::ZERO, 0.01), None);
        assert_eq!(r.step([false; 4], Vec2::Y, 0.01), Some(Direction::Up));
    }
}
