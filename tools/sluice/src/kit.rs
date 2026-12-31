//! The pieces every screen is made of.

use crate::{
    act::Act,
    desk::{Desk, FieldId},
    draw::{El, bold, col, el, hue, icon, row, space, text},
    face,
};
use bevy::prelude::*;
use oz_input::{device::Device, pad::Family};

/// How much a button wants to be pressed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The one thing most people want here.
    Main,
    Plain,
    /// Only seen when it is pointed at.
    Quiet,
    Danger,
}

impl Desk {
    /// The pointer or the cursor is on it.
    pub fn lit(&self, act: &Act) -> bool {
        self.hover.as_ref() == Some(act) || self.on(act)
    }
    /// The cursor is.
    pub fn on(&self, act: &Act) -> bool {
        self.cursor && self.focus.as_ref() == Some(act)
    }
}

/// The frame around what the cursor is on.
pub fn ring(e: El, desk: &Desk, act: &Act, edge: Color) -> El {
    if desk.on(act) { e.edge(hue::AQUA).glow(hue::AQUA.with_alpha(0.55)) } else { e.edge(edge).glow(hue::AQUA.with_alpha(0.0)) }
}

fn colors(desk: &Desk, act: &Act, tone: Tone) -> (Color, Color) {
    let lit = desk.lit(act);
    match tone {
        Tone::Main => (if lit { Color::srgb(0.42, 0.95, 0.87) } else { hue::AQUA }, hue::DARK),
        Tone::Plain => (if lit { hue::LIFTED } else { hue::RAISED }, hue::INK),
        Tone::Quiet => (if lit { hue::LIFTED } else { hue::LIFTED.with_alpha(0.0) }, if lit { hue::INK } else { hue::SOFT }),
        Tone::Danger => (if lit { Color::srgba(0.62, 0.20, 0.24, 0.98) } else { Color::srgba(0.36, 0.13, 0.18, 0.95) }, if lit { hue::INK } else { hue::RED }),
    }
}

pub fn button(desk: &Desk, sign: Option<char>, label: &str, act: Act, tone: Tone) -> El {
    let (back, ink) = colors(desk, &act, tone);
    let e = row().gap(8.0).pad(14.0, 0.0).high(38.0).round(10.0).back(back).maybe(sign.map(|s| icon(s, 17.0, ink))).maybe((!label.is_empty()).then(|| bold(label, 15.0, ink))).node(|n| n.justify_content = JustifyContent::Center);
    ring(e, desk, &act, Color::NONE).act(act)
}

/// Large, for the one or two things a screen is about.
pub fn big(desk: &Desk, sign: char, label: &str, act: Act, tone: Tone) -> El {
    let (back, ink) = colors(desk, &act, tone);
    let e = row().gap(11.0).pad(22.0, 0.0).high(52.0).round(14.0).back(back).kid(icon(sign, 22.0, ink)).kid(bold(label, 19.0, ink)).node(|n| n.justify_content = JustifyContent::Center);
    ring(e, desk, &act, Color::NONE).act(act)
}

/// Only a sign; what it does is said in the line at the bottom while it is pointed at.
pub fn dot(desk: &Desk, sign: char, act: Act, tone: Tone) -> El {
    let (back, ink) = colors(desk, &act, tone);
    let e = el().wide(36.0).high(36.0).round(10.0).back(back).centre().kid(icon(sign, 18.0, ink));
    ring(e, desk, &act, Color::NONE).act(act)
}

/// A switch, a slider or a choice between arrows.
pub fn stepper(desk: &Desk, n: usize, value: &str) -> El {
    let arrow = |by: i32, sign: char| {
        let act = Act::Step(n, by);
        dot(desk, sign, act, Tone::Plain)
    };
    row().gap(6.0).kid(arrow(-1, face::icon::LESS)).kid(el().wide(132.0).centre().kid(bold(value, 14.5, hue::INK))).kid(arrow(1, face::icon::PLUS))
}

pub fn switch(desk: &Desk, n: usize, on: bool) -> El {
    let act = Act::Step(n, 1);
    let knob = el().wide(20.0).high(20.0).round(10.0).back(if on { hue::DARK } else { hue::SOFT });
    let e = row().wide(54.0).high(30.0).pad(4.0, 0.0).round(15.0).back(if on { hue::AQUA } else if desk.lit(&act) { hue::LIFTED } else { hue::RAISED }).node(|n| n.justify_content = if on { JustifyContent::FlexEnd } else { JustifyContent::FlexStart }).kid(knob);
    ring(e, desk, &act, hue::EDGE).act(act)
}

/// Somewhere to type. `wide` 0 takes what room there is.
pub fn field(desk: &Desk, id: FieldId, hint: &str, size: f32, wide: f32) -> El {
    let act = Act::Field(id);
    let (f, on) = (desk.words(id), desk.typing == Some(id));
    let lit = on && (desk.clock * 1.8).fract() < 0.6;
    let high = size * 1.32;
    let words = if f.is_empty() {
        // (The caret stands before the hint.)
        text(if lit { format!("{}{hint}", crate::plain::CARET) } else { hint.to_string() }, size, hue::DIM)
    } else {
        text(f.shown(lit), size, hue::INK)
    };
    let room = if wide > 0.0 { wide - 28.0 } else { 280.0 };
    // Longer than its box: the end is what one wants to see.
    let long = !f.lines && face::width(&f.text, size, false) > room;
    let words = if f.lines { words.wraps() } else { words };
    let inner = row().grow().clip().node(|n| {
        n.justify_content = if long { JustifyContent::FlexEnd } else { JustifyContent::FlexStart };
        n.min_height = Val::Px(high);
    });
    let words = if f.all && !f.is_empty() { words.back(hue::BLUE.with_alpha(0.45)).round(4.0) } else { words };
    let e = row().round(11.0).pad(13.0, 9.0).back(if on { hue::NIGHT.with_alpha(0.95) } else if desk.lit(&act) { hue::RAISED } else { hue::NIGHT.with_alpha(0.7) }).kid(inner.kid(words));
    let e = if wide > 0.0 { e.wide(wide) } else { e.grow() };
    let e = if on && !desk.on(&act) { e.edge(hue::AQUA.with_alpha(0.8)).glow(hue::AQUA.with_alpha(0.0)) } else { ring(e, desk, &act, hue::EDGE) };
    e.act(act)
}

/// A button as it is printed on what one holds, and what it does.
pub fn hint(button: &str, what: &str) -> El {
    row()
        .gap(6.0)
        .kid(el().high(21.0).pad(7.0, 0.0).round(6.0).back(hue::RAISED).edge(hue::EDGE).centre().node(|n| n.min_width = Val::Px(23.0)).kid(bold(button, 11.5, hue::INK)))
        .kid(text(what, 13.0, hue::SOFT))
}

/// What a button is called on the device in hand.
pub fn called(desk: &Desk, pad: GamepadButton, key: &'static str) -> &'static str {
    called_on(desk.device, desk.family, pad, key)
}

fn called_on(device: Device, family: Family, pad: GamepadButton, key: &'static str) -> &'static str {
    if device.is_pad() { family.label(pad) } else { key }
}

/// Someone's sign: the first letter of their name on their color.
pub fn face_of(name: &str, color: u8, size: f32) -> El {
    let letter: String = name.chars().find(|c| c.is_alphanumeric()).map_or("?".into(), |c| c.to_uppercase().collect());
    el().wide(size).high(size).round(size * 0.5).back(hue::person(color)).centre().kid(bold(letter, size * 0.52, hue::DARK))
}

/// A window over the others.
pub fn dialog(title: &str, wide: f32, desk: &Desk, body: El) -> El {
    let wide = wide.min(desk.size.x - 32.0);
    let box_ = col()
        .wide(wide)
        .round(20.0)
        .pad(24.0, 20.0)
        .gap(16.0)
        .back(hue::SOLID)
        .edge(hue::EDGE)
        .blocks()
        .rises()
        .node(|n| n.max_height = Val::Px(desk.size.y - 40.0))
        .kid(row().full().kid(bold(title, 24.0, hue::INK)).kid(space()).kid(dot(desk, face::icon::CLOSE, Act::Back, Tone::Quiet)))
        .kid(body);
    el().full().tall().at(Val::ZERO, Val::ZERO).back(Color::srgba(0.010, 0.018, 0.035, 0.80)).blocks().centre().above(20).kid(box_)
}
