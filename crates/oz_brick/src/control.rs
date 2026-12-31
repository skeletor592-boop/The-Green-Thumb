//! The in-game controller, and the channels that turn it into signals.

use serde::{Deserialize, Serialize};

/// Everything a thumb or finger can push on the in-game controller, one direction each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ctl {
    LUp, LDown, LLeft, LRight,
    RUp, RDown, RLeft, RRight,
    LT, RT, LB, RB,
    A, B, X, Y,
    DUp, DDown, DLeft, DRight,
}

impl Ctl {
    pub const ALL: [Ctl; 20] = [
        Ctl::LUp, Ctl::LDown, Ctl::LLeft, Ctl::LRight, Ctl::RUp, Ctl::RDown, Ctl::RLeft, Ctl::RRight, Ctl::LT, Ctl::RT, Ctl::LB, Ctl::RB, Ctl::A, Ctl::B, Ctl::X, Ctl::Y,
        Ctl::DUp, Ctl::DDown, Ctl::DLeft, Ctl::DRight,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Ctl::LUp => "L-stick up", Ctl::LDown => "L-stick down", Ctl::LLeft => "L-stick left", Ctl::LRight => "L-stick right",
            Ctl::RUp => "R-stick up", Ctl::RDown => "R-stick down", Ctl::RLeft => "R-stick left", Ctl::RRight => "R-stick right",
            Ctl::LT => "LT", Ctl::RT => "RT", Ctl::LB => "LB", Ctl::RB => "RB", Ctl::A => "A", Ctl::B => "B", Ctl::X => "X", Ctl::Y => "Y",
            Ctl::DUp => "D-pad up", Ctl::DDown => "D-pad down", Ctl::DLeft => "D-pad left", Ctl::DRight => "D-pad right",
        }
    }

    /// The other end of the same stick axis or D-pad arm.
    pub fn opposite(self) -> Option<Ctl> {
        use Ctl::*;
        Some(match self {
            LUp => LDown, LDown => LUp, LLeft => LRight, LRight => LLeft, RUp => RDown, RDown => RUp, RLeft => RRight, RRight => RLeft,
            DUp => DDown, DDown => DUp, DLeft => DRight, DRight => DLeft, LT => RT, RT => LT, LB => RB, RB => LB,
            _ => return None,
        })
    }
}

/// How far each control is pushed, 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pad(pub [f32; 20]);

impl Pad {
    pub fn get(&self, c: Ctl) -> f32 {
        self.0[c as usize]
    }

    pub fn set(&mut self, c: Ctl, v: f32) {
        self.0[c as usize] = v.clamp(0.0, 1.0);
    }

    pub fn with(mut self, c: Ctl, v: f32) -> Self {
        self.set(c, v);
        self
    }

    /// For the network: a byte each.
    pub fn pack(&self) -> [u8; 20] {
        self.0.map(|v| (v * 255.0).round() as u8)
    }

    pub fn unpack(b: [u8; 20]) -> Self {
        Self(b.map(|v| v as f32 / 255.0))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    /// On while held.
    #[default]
    Hold,
    /// Press for on, press again for off.
    Toggle,
    /// Moves while held and stays where it was left, like a crane lever.
    Stay,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Hold, Mode::Toggle, Mode::Stay];
    pub fn name(self) -> &'static str {
        match self {
            Mode::Hold => "Hold",
            Mode::Toggle => "Toggle",
            Mode::Stay => "Stay",
        }
    }
    pub fn blurb(self) -> &'static str {
        match self {
            Mode::Hold => "Works while you hold it",
            Mode::Toggle => "Press on, press off",
            Mode::Stay => "Stays where you leave it",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Channel {
    pub name: String,
    pub plus: Vec<Ctl>,
    pub minus: Vec<Ctl>,
    pub mode: Mode,
    /// How quickly it answers: 1 is at once, small is gentle.
    pub snap: f32,
}

impl Channel {
    pub fn new(name: &str, plus: &[Ctl], minus: &[Ctl]) -> Self {
        Self { name: name.into(), plus: plus.to_vec(), minus: minus.to_vec(), mode: Mode::Hold, snap: 1.0 }
    }

    pub fn raw(&self, pad: &Pad) -> f32 {
        let most = |list: &[Ctl]| list.iter().map(|c| pad.get(*c)).fold(0.0, f32::max);
        most(&self.plus) - most(&self.minus)
    }
}

pub const CHANNELS: usize = 8;

/// Named but empty: mapping them is the player's job.
pub fn blank_channels() -> Vec<Channel> {
    (1..=CHANNELS).map(|n| Channel::new(&format!("Channel {n}"), &[], &[])).collect()
}

/// What a channel remembers between ticks.
#[derive(Clone, Copy, Debug, Default)]
pub struct Memory {
    pub out: f32,
    held: bool,
    on: f32,
}

impl Memory {
    pub fn step(&mut self, channel: &Channel, pad: &Pad, dt: f32) -> f32 {
        let raw = channel.raw(pad);
        let target = match channel.mode {
            Mode::Hold => raw,
            Mode::Toggle => {
                let pressed = raw.abs() > 0.5;
                if pressed && !self.held {
                    self.on = if self.on == 0.0 { raw.signum() } else { 0.0 };
                }
                self.held = pressed;
                self.on
            }
            Mode::Stay => {
                self.on = (self.on + raw * dt * 1.2).clamp(-1.0, 1.0);
                self.on
            }
        };
        let step = if channel.snap >= 0.99 { 2.0 } else { dt * (0.4 + channel.snap * 12.0) };
        self.out += (target - self.out).clamp(-step, step);
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_modes() {
        let mut c = Channel::new("t", &[Ctl::A], &[Ctl::B]);
        let (on, off) = (Pad::default().with(Ctl::A, 1.0), Pad::default());
        let mut m = Memory::default();
        assert_eq!(m.step(&c, &on, 0.1), 1.0);
        assert_eq!(m.step(&c, &off, 0.1), 0.0);
        c.mode = Mode::Toggle;
        let mut m = Memory::default();
        m.step(&c, &on, 0.1);
        assert_eq!(m.step(&c, &off, 0.1), 1.0);
        m.step(&c, &on, 0.1);
        assert_eq!(m.step(&c, &off, 0.1), 0.0);
        c.mode = Mode::Stay;
        let mut m = Memory::default();
        m.step(&c, &on, 0.25);
        let left = m.step(&c, &off, 0.25);
        assert!(left > 0.2 && left < 0.4);
    }

    #[test]
    fn pads_survive_packing() {
        let p = Pad::default().with(Ctl::LUp, 0.5).with(Ctl::DRight, 1.0);
        let q = Pad::unpack(p.pack());
        assert!(p.0.iter().zip(q.0).all(|(a, b)| (a - b).abs() < 0.003));
    }
}
