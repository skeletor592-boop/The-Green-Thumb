//! Drives the window from a script, for pictures and for checking screens without hands:
//! `SLUICE_SCRIPT="wait 1; click 300 400; shot room" SLUICE_SHOTS=dir sluice`.
//!
//! `wait SECONDS`, `key NAME`, `type TEXT`, `move X Y`, `click X Y`, `pad BUTTON`, `drop PATH`,
//! `hover`, `join FILE` (reads a code), `code FILE` (writes ours), `until in|cards N|done|people N`,
//! `shot NAME`, `quit`. `SLUICE_SIZE=1280x800` sets the size.

use crate::{act, desk::Desk, engine::room::{Cmd, State, Target}};
use bevy::{
    input::{
        ButtonState, InputSystems,
        gamepad::{GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent, RawGamepadEvent},
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    window::PrimaryWindow,
};
use oz_input::pad::button_named;
use std::{collections::VecDeque, path::PathBuf};

#[derive(Resource)]
pub struct Script {
    steps: VecDeque<String>,
    wait: f32,
    dir: PathBuf,
    /// Let go of these next.
    held: (Option<KeyCode>, Option<GamepadButton>, bool),
    pad: Option<Entity>,
    last: String,
    vain: u32,
}

pub fn size() -> Option<(u32, u32)> {
    let text = std::env::var("SLUICE_SIZE").ok()?;
    let (w, h) = text.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

pub fn install(app: &mut App) {
    let Ok(script) = std::env::var("SLUICE_SCRIPT") else { return };
    let steps = script.split(';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    let dir = std::env::var_os("SLUICE_SHOTS").map_or_else(|| ".".into(), PathBuf::from);
    app.insert_resource(Script { steps, wait: 0.5, dir, held: (None, None, false), pad: None, last: String::new(), vain: 0 }).add_systems(PreUpdate, play.after(InputSystems).before(bevy::ui::UiSystems::Focus));
}

fn key_named(name: &str) -> Option<(KeyCode, Key)> {
    Some(match name {
        "Enter" => (KeyCode::Enter, Key::Enter),
        "Escape" => (KeyCode::Escape, Key::Escape),
        "Tab" => (KeyCode::Tab, Key::Tab),
        "Up" => (KeyCode::ArrowUp, Key::ArrowUp),
        "Down" => (KeyCode::ArrowDown, Key::ArrowDown),
        "Left" => (KeyCode::ArrowLeft, Key::ArrowLeft),
        "Right" => (KeyCode::ArrowRight, Key::ArrowRight),
        "Backspace" => (KeyCode::Backspace, Key::Backspace),
        "F1" => (KeyCode::F1, Key::F1),
        _ => return None,
    })
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut script: ResMut<Script>,
    mut desk: ResMut<Desk>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut typed: MessageWriter<KeyboardInput>,
    mut files: MessageWriter<FileDragAndDrop>,
    mut raw: MessageWriter<RawGamepadEvent>,
    mut plug: MessageWriter<GamepadConnectionEvent>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) {
    let script = &mut *script;
    let Ok((window, mut pane)) = windows.single_mut() else { return };
    // (A screen without a window manager gives nobody the focus, and controllers need it.)
    if !pane.focused {
        pane.focused = true;
    }
    let (key, button, clicked) = std::mem::take(&mut script.held);
    if let Some(key) = key {
        keys.release(key);
    }
    if let (Some(button), Some(pad)) = (button, script.pad) {
        raw.write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, button, 0.0)));
    }
    if clicked {
        mouse.release(MouseButton::Left);
    }
    script.wait -= time.delta_secs();
    if script.wait > 0.0 {
        return;
    }
    let Some(step) = script.steps.pop_front() else { return };
    // What is waited for in vain must not hold up a whole run.
    if script.last == step {
        script.vain += 1;
    } else {
        (script.last, script.vain) = (step.clone(), 0);
    }
    if script.vain > 100 {
        error!("waited in vain: {step}");
        exit.write(AppExit::Success);
        return;
    }
    let (what, rest) = step.split_once(' ').unwrap_or((&step, ""));
    let point = || rest.split_once(' ').and_then(|(x, y)| Some(Vec2::new(x.parse().ok()?, y.parse().ok()?)));
    script.wait = 0.12;
    let mut press = |code: KeyCode, key: Key, text: Option<&str>| {
        typed.write(KeyboardInput { key_code: code, logical_key: key, state: ButtonState::Pressed, text: text.map(Into::into), repeat: false, window });
    };
    match what {
        "wait" => script.wait = rest.parse().unwrap_or(1.0),
        "key" => {
            if let Some((code, key)) = key_named(rest) {
                keys.press(code);
                script.held.0 = Some(code);
                press(code, key, None);
            }
        }
        "type" => rest.chars().for_each(|c| press(KeyCode::KeyA, Key::Character(c.to_string().into()), Some(c.encode_utf8(&mut [0; 4])))),
        "move" | "click" => {
            if let Some(to) = point() {
                pane.set_cursor_position(Some(to));
                desk.cursor = false;
                if what == "click" {
                    // (Pointed at first, as a hand would.)
                    script.steps.push_front("press".into());
                }
            }
        }
        "press" => {
            mouse.press(MouseButton::Left);
            script.held.2 = true;
        }
        "pad" => {
            let Some(pad) = script.pad else {
                // Plugged in now, pressed next time.
                let pad = commands.spawn_empty().id();
                plug.write(GamepadConnectionEvent::new(pad, GamepadConnection::Connected { name: "Test pad".into(), vendor_id: Some(0x045e), product_id: None }));
                script.pad = Some(pad);
                script.steps.push_front(step);
                return;
            };
            if let Some(button) = button_named(rest) {
                raw.write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, button, 1.0)));
                script.held.1 = Some(button);
            }
        }
        "drop" => {
            files.write(FileDragAndDrop::DroppedFile { window, path_buf: rest.into() });
        }
        "hover" => {
            files.write(FileDragAndDrop::HoveredFile { window, path_buf: "a".into() });
        }
        "join" => {
            // (Written by the other window, sooner or later.)
            match std::fs::read_to_string(rest).ok().and_then(|t| Target::read(&t)) {
                Some(target) => {
                    if let Some(engine) = &desk.engine {
                        engine.tell(Cmd::Join(target));
                    }
                }
                None => script.steps.push_front(step),
            }
        }
        "code" => match desk.view.invite.clone() {
            Some(invite) => {
                let _ = std::fs::write(rest, invite);
            }
            None => script.steps.push_front(step),
        },
        "until" => {
            let (what, n) = rest.split_once(' ').unwrap_or((rest, "0"));
            let n: usize = n.parse().unwrap_or(0);
            let there = match what {
                "in" => desk.is_in(),
                "cards" => desk.view.cards.len() >= n,
                "people" => desk.view.people.len() >= n,
                "done" => desk.view.cards.iter().all(|c| matches!(c.state, State::Done(_) | State::Mine)),
                _ => true,
            };
            if !there {
                script.steps.push_front(step);
            }
        }
        "act" => {
            if rest == "browse" {
                act::perform(&act::Act::AddFiles, &mut desk, &mut default());
            }
        }
        "shot" => {
            let path = script.dir.join(format!("{rest}.png"));
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            script.wait = 0.4;
        }
        "quit" => {
            exit.write(AppExit::Success);
        }
        _ => warn!("no such step: {step}"),
    }
}
