//! Menu navigation: arrows, D-pad and left stick as one, one step a press, then repeating
//! while held.

use crate::hands::{Bind, Devices};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// What a menu should do this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Nav {
    pub step: Option<Direction>,
    pub accept: bool,
    pub back: bool,
    pub tab_prev: bool,
    pub tab_next: bool,
}

/// The stick must pass the first to step and drop under the second to step again.
const STICK_ON: f32 = 0.62;
const STICK_OFF: f32 = 0.35;
/// Seconds before a held direction repeats, and between repeats at first and in the end.
const WAIT: f32 = 0.38;
const EVERY: f32 = 0.12;
const FASTEST: f32 = 0.05;

#[derive(Default, Debug)]
pub struct Repeat {
    held: Option<Direction>,
    left: f32,
    count: u32,
}

const WAYS: [(Direction, KeyCode, GamepadButton); 4] = [
    (Direction::Up, KeyCode::ArrowUp, GamepadButton::DPadUp),
    (Direction::Down, KeyCode::ArrowDown, GamepadButton::DPadDown),
    (Direction::Left, KeyCode::ArrowLeft, GamepadButton::DPadLeft),
    (Direction::Right, KeyCode::ArrowRight, GamepadButton::DPadRight),
];

/// The letters under the left hand, for pages where nothing is written.
const LETTERS: [(Direction, KeyCode); 4] = [(Direction::Up, KeyCode::KeyW), (Direction::Down, KeyCode::KeyS), (Direction::Left, KeyCode::KeyA), (Direction::Right, KeyCode::KeyD)];

impl Repeat {
    /// The same walk with W, A, S and D. Needs a `Repeat` of its own.
    pub fn letters(&mut self, d: &Devices, dt: f32) -> Option<Direction> {
        let find = |on: &dyn Fn(Bind) -> bool| LETTERS.iter().find(|(_, key)| on(Bind::Key(*key))).map(|w| w.0);
        let fresh = find(&|b| d.hit(b));
        self.walk(fresh.or_else(|| find(&|b| d.down(b))), fresh.is_some(), dt)
    }

    pub fn step(&mut self, d: &Devices, dt: f32) -> Nav {
        // A fresh press wins over whatever is held already.
        let fresh = WAYS.iter().find(|(_, key, pad)| d.hit(Bind::Key(*key)) || d.hit(Bind::Pad(*pad))).map(|w| w.0);
        let pressed = fresh.or_else(|| WAYS.iter().find(|(_, key, pad)| d.down(Bind::Key(*key)) || d.down(Bind::Pad(*pad))).map(|w| w.0));
        let way = pressed.or_else(|| self.stick(d.left));
        let hit = |key: KeyCode| d.hit(Bind::Key(key));
        let pad = |button: GamepadButton| d.hit(Bind::Pad(button));
        Nav {
            step: self.walk(way, fresh.is_some(), dt),
            accept: hit(KeyCode::Enter) || hit(KeyCode::NumpadEnter) || pad(GamepadButton::South),
            back: hit(KeyCode::Escape) || pad(GamepadButton::East),
            tab_prev: hit(KeyCode::PageUp) || pad(GamepadButton::LeftTrigger),
            tab_next: hit(KeyCode::PageDown) || hit(KeyCode::Tab) || pad(GamepadButton::RightTrigger),
        }
    }

    fn stick(&self, stick: Vec2) -> Option<Direction> {
        let push = stick.abs().max_element();
        if push < if self.held.is_some() { STICK_OFF } else { STICK_ON } {
            return None;
        }
        // On the diagonal between two directions it stays with the one it has.
        if self.held.is_some() && (stick.x.abs() - stick.y.abs()).abs() < 0.14 {
            return self.held;
        }
        Some(if stick.y.abs() >= stick.x.abs() {
            if stick.y > 0.0 { Direction::Up } else { Direction::Down }
        } else if stick.x < 0.0 {
            Direction::Left
        } else {
            Direction::Right
        })
    }

    fn walk(&mut self, way: Option<Direction>, fresh: bool, dt: f32) -> Option<Direction> {
        if way != self.held || fresh {
            *self = Self { held: way, left: WAIT, count: 0 };
            return way;
        }
        self.left -= dt;
        if way.is_none() || self.left > 0.0 {
            return None;
        }
        self.count += 1;
        self.left += (EVERY - 0.01 * self.count as f32).max(FASTEST);
        way
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;

    fn steps(repeat: &mut Repeat, stick: Vec2, frames: usize) -> usize {
        let d = Devices { left: stick, ..default() };
        (0..frames).filter(|_| repeat.step(&d, DT).step.is_some()).count()
    }

    #[test]
    fn a_flick_moves_once_and_a_hold_repeats() {
        let mut r = Repeat::default();
        assert_eq!(steps(&mut r, Vec2::Y, 12), 1);
        assert_eq!(steps(&mut r, Vec2::ZERO, 3), 0);
        assert!(steps(&mut r, Vec2::Y, 90) > 6);
    }

    #[test]
    fn a_wobbling_or_diagonal_stick_does_not_chatter() {
        let mut r = Repeat::default();
        let mut moves = 0;
        for i in 0..20 {
            moves += steps(&mut r, Vec2::new(0.0, if i % 2 == 0 { 0.65 } else { 0.5 }), 1);
        }
        assert_eq!(moves, 1);
        assert_eq!(steps(&mut r, Vec2::new(0.68, 0.7), 1), 0);
    }

    #[test]
    fn a_new_press_steps_even_while_another_is_held() {
        let mut r = Repeat::default();
        let mut d = Devices::default();
        d.press(Bind::Pad(GamepadButton::DPadDown));
        assert_eq!(r.step(&d, DT).step, Some(Direction::Down));
        d.hit.clear();
        assert_eq!(r.step(&d, DT).step, None);
        d.press(Bind::Pad(GamepadButton::DPadRight));
        assert_eq!(r.step(&d, DT).step, Some(Direction::Right));
    }
}
