//! Drives the game from a script, for pictures and for checking things without hands:
//! `NIGHTPATCH_SCRIPT="wait 1; look 0 1.6 2 0 -5; shot room" NIGHTPATCH_SHOTS=dir nightpatch`.
//! A frame is a thirtieth of a second here however long it takes to draw.

use bevy::{
    input::{ButtonState, InputSystems, keyboard::{Key, KeyboardInput}},
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
    time::TimeUpdateStrategy,
};
use std::{collections::VecDeque, path::PathBuf, time::Duration};

#[derive(Resource)]
pub struct Script {
    steps: VecDeque<Vec<String>>,
    wait: u32,
    held: Vec<(KeyCode, u32)>,
    /// Buttons of a made-up controller, and for how many frames more.
    pads: Vec<(GamepadButton, u32)>,
    dir: PathBuf,
    /// Where the camera is nailed: place, turn, tilt, how wide it sees.
    pub nailed: Option<(Vec3, f32, f32, f32)>,
    left: u32,
}

pub fn wanted() -> bool {
    std::env::var_os("NIGHTPATCH_SCRIPT").is_some()
}

pub fn install(app: &mut App) {
    let Ok(script) = std::env::var("NIGHTPATCH_SCRIPT") else { return };
    let steps = script.split(';').map(|s| s.split_whitespace().map(String::from).collect::<Vec<_>>()).filter(|s| !s.is_empty()).collect();
    let dir = std::env::var_os("NIGHTPATCH_SHOTS").map_or_else(|| PathBuf::from("."), PathBuf::from);
    app.insert_resource(bevy::winit::WinitSettings { focused_mode: bevy::winit::UpdateMode::Continuous, unfocused_mode: bevy::winit::UpdateMode::Continuous });
    app.insert_resource(Script { steps, wait: 5, held: Vec::new(), pads: Vec::new(), dir, nailed: None, left: 0 })
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / 30.0)))
        .add_systems(PreUpdate, play.after(InputSystems).before(oz_shell::Deaf));
}

fn play(mut commands: Commands, mut script: ResMut<Script>, mut keys: ResMut<ButtonInput<KeyCode>>, mut mouse: ResMut<ButtonInput<MouseButton>>, mut exit: MessageWriter<AppExit>, mut windows: Query<(Entity, &mut Window)>, mut typed: MessageWriter<KeyboardInput>, midi: Res<crate::midi::Midi>, mut pads: Query<&mut Gamepad>) {
    for mut p in &mut pads {
        for b in script.pads.iter_mut().filter_map(|b| { b.1 = b.1.saturating_sub(1); (b.1 == 0).then_some(b.0) }) {
            p.digital_mut().release(b);
        }
    }
    script.pads.retain(|b| b.1 > 0);
    let mut up = Vec::new();
    for (key, left) in &mut script.held {
        *left = left.saturating_sub(1);
        if *left == 0 {
            up.push(*key);
        }
    }
    script.held.retain(|h| h.1 > 0);
    up.into_iter().for_each(|k| keys.release(k));
    if script.wait > 0 {
        script.wait -= 1;
        return;
    }
    let Some(step) = script.steps.pop_front() else {
        script.left += 1;
        if script.left > 12 {
            exit.write(AppExit::Success);
        }
        return;
    };
    let num = |n: usize| step.get(n).and_then(|s| s.parse::<f32>().ok());
    match step[0].as_str() {
        "wait" => script.wait = (num(1).unwrap_or(1.0) * 30.0) as u32,
        "look" => script.nailed = Some((Vec3::new(num(1).unwrap_or(0.0), num(2).unwrap_or(1.6), num(3).unwrap_or(0.0)), num(4).unwrap_or(0.0).to_radians(), num(5).unwrap_or(0.0).to_radians(), num(6).unwrap_or(65.0).to_radians())),
        "free" => script.nailed = None,
        "key" | "hold" => {
            let key = oz_core_key(step.get(1).map_or("", |s| s));
            keys.press(key);
            let long = (num(2).unwrap_or(0.0) * 30.0) as u32 + 2;
            script.held.push((key, long));
        }
        "move" => {
            if let Some((_, mut w)) = windows.iter_mut().next() {
                w.set_cursor_position(Some(Vec2::new(num(1).unwrap_or(0.0), num(2).unwrap_or(0.0))));
            }
        }
        "type" => {
            let Some((window, _)) = windows.iter().next() else { return };
            let words = step[1..].join(" ");
            typed.write_batch(words.chars().map(|c| KeyboardInput { key_code: KeyCode::F24, logical_key: if c == ' ' { Key::Space } else { Key::Character(c.to_string().into()) }, state: ButtonState::Pressed, text: None, repeat: false, window }));
        }
        // A controller: `pad south 0.5`, `stick lx ly rx ry`. The first of them plugs it in.
        "pad" | "stick" => {
            let Ok(mut p) = pads.single_mut() else {
                commands.spawn(Gamepad::default());
                script.steps.push_front(step);
                return;
            };
            if step[0] == "pad" {
                if let Some(b) = step.get(1).and_then(|b| oz_input::pad::button_named(b)) {
                    p.digital_mut().press(b);
                    script.pads.push((b, (num(2).unwrap_or(0.0) * 30.0) as u32 + 2));
                }
            } else {
                for (n, a) in [GamepadAxis::LeftStickX, GamepadAxis::LeftStickY, GamepadAxis::RightStickX, GamepadAxis::RightStickY].into_iter().enumerate() {
                    p.analog_mut().set(a, num(n + 1).unwrap_or(0.0));
                }
            }
        }
        // Three bytes from a MIDI keyboard or controller.
        "midi" => midi.pretend(&[1, 2, 3].map(|n| num(n).unwrap_or(0.0) as u8)),
        "press" => mouse.press(MouseButton::Left),
        "release" => mouse.release(MouseButton::Left),
        "shot" => {
            let path = script.dir.join(format!("{}.png", step.get(1).map_or("shot", |s| s)));
            script.wait = 3;
            commands.spawn(Screenshot::primary_window()).observe(move |shot: On<ScreenshotCaptured>| {
                if let Ok(image) = shot.image.clone().try_into_dynamic() {
                    let _ = image.to_rgb8().save(&path);
                }
            });
        }
        other => warn!("the script says {other:?}, whatever that is"),
    }
}

fn oz_core_key(name: &str) -> KeyCode {
    use KeyCode::*;
    match name {
        "Tab" => Tab, "Escape" => Escape, "Enter" => Enter, "Space" => Space, "Up" => ArrowUp, "Down" => ArrowDown, "Left" => ArrowLeft, "Right" => ArrowRight,
        "A" => KeyA, "B" => KeyB, "C" => KeyC, "D" => KeyD, "E" => KeyE, "F" => KeyF, "G" => KeyG, "H" => KeyH, "M" => KeyM, "K" => KeyK, "L" => KeyL, "N" => KeyN, "P" => KeyP, "Q" => KeyQ, "R" => KeyR, "S" => KeyS, "T" => KeyT, "V" => KeyV, "W" => KeyW, "X" => KeyX, "Z" => KeyZ,
        "F1" => F1, "F2" => F2, "F5" => F5, "1" => Digit1, "2" => Digit2, _ => F24,
    }
}
