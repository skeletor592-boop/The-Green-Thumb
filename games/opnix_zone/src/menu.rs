//! What can be chosen on the shelf, and choosing it with a controller, a keyboard or a mouse.
//! No drawing here: [`crate::shelf`] shows whatever this says.

use crate::{
    games::GAMES,
    keeping::Settings,
};
use bevy::{
    input::{
        gamepad::{GamepadButton as G, GamepadRumbleRequest},
        mouse::AccumulatedMouseMotion,
    },
    prelude::*,
    ui::UiGlobalTransform,
};
use oz_input::{
    device::{Device, keyboard_touched, pad_touched},
    nav::{Direction, Repeater},
    pad::Family,
    rumble,
    stick::{self, Tuning},
};

/// The row under the games.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extra {
    Volume,
    Fullscreen,
    Quit,
}

pub const EXTRAS: [Extra; 3] = [Extra::Volume, Extra::Fullscreen, Extra::Quit];

/// Something to choose. Also marks its node on screen, for the mouse.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Game(usize),
    Extra(Extra),
}

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cursor {
    /// The game in front, also while the cursor is below.
    pub game: usize,
    pub on: Item,
}

impl Cursor {
    pub fn at(game: usize) -> Self {
        Self { game, on: Item::Game(game) }
    }

    fn put(&mut self, item: Item) {
        self.on = item;
        if let Item::Game(game) = item {
            self.game = game;
        }
    }

    fn step(&mut self, direction: Direction) {
        let turn = |at: usize, count: usize| if direction == Direction::Left { (at + count - 1) % count } else { (at + 1) % count };
        let next = match (direction, self.on) {
            (Direction::Up | Direction::Down, Item::Game(_)) => Item::Extra(EXTRAS[0]),
            (Direction::Up | Direction::Down, Item::Extra(_)) => Item::Game(self.game),
            (_, Item::Game(game)) => Item::Game(turn(game, GAMES.len())),
            (_, Item::Extra(extra)) => Item::Extra(EXTRAS[turn(EXTRAS.iter().position(|e| *e == extra).unwrap_or(0), EXTRAS.len())]),
        };
        self.put(next);
    }
}

/// Which device the player holds, for the hints and the mouse pointer.
#[derive(Resource, Default)]
pub struct Hand {
    pub device: Device,
    pub family: Family,
}

/// What just happened, to be heard and shown.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Happened {
    Moved,
    Changed,
    Back,
    /// Off into this game.
    Picked(usize),
    Quit,
}

/// Once something was picked nothing else can be.
#[derive(Resource, Default)]
pub struct Leaving(pub Option<Happened>);

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hand>().init_resource::<Leaving>().add_message::<Happened>().add_systems(Update, choose);
    }
}

/// The next of five steps, and silence after the last.
fn louder(volume: f32) -> f32 {
    let step = (volume * 5.0 + 0.01).floor() + 1.0;
    if step > 5.0 { 0.0 } else { step / 5.0 }
}

#[allow(clippy::too_many_arguments)]
pub fn choose(
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    (mouse, motion): (Res<ButtonInput<MouseButton>>, Res<AccumulatedMouseMotion>),
    pads: Query<(Entity, &Gamepad, Option<&Name>)>,
    windows: Query<&Window>,
    nodes: Query<(&Item, &ComputedNode, &UiGlobalTransform)>,
    mut hand: ResMut<Hand>,
    mut cursor: ResMut<Cursor>,
    mut settings: ResMut<Settings>,
    mut leaving: ResMut<Leaving>,
    mut happened: MessageWriter<Happened>,
    mut shake: MessageWriter<GamepadRumbleRequest>,
    mut repeat: Local<Repeater>,
    mut pointer: Local<Option<Vec2>>,
) {
    use KeyCode as K;
    let touched = pads.iter().find(|(_, pad, _)| pad_touched(pad));
    let device = hand.device.update(keyboard_touched(&keys, &mouse, motion.delta), touched.map(|(e, ..)| e));
    let family = touched.map_or(hand.family, |(_, pad, name)| Family::of(pad, name.map(Name::as_str)));
    if (hand.device, hand.family) != (device, family) {
        *hand = Hand { device, family };
    }
    // (A tap can be over within one slow frame: then it is no longer held, but was just pressed.)
    let held = |button: G, arrow: K, letter: K| pads.iter().any(|(_, pad, _)| pad.pressed(button) || pad.just_pressed(button)) || keys.any_pressed([arrow, letter]) || keys.any_just_pressed([arrow, letter]);
    let digital = [held(G::DPadUp, K::ArrowUp, K::KeyW), held(G::DPadDown, K::ArrowDown, K::KeyS), held(G::DPadLeft, K::ArrowLeft, K::KeyA), held(G::DPadRight, K::ArrowRight, K::KeyD)];
    let push = pads.iter().map(|(_, pad, _)| stick::shape(pad.left_stick(), Tuning::default())).max_by(|a, b| a.length().total_cmp(&b.length())).unwrap_or_default();
    let direction = repeat.step(digital, push, time.delta_secs());

    // The mouse chooses by moving onto something. One that lies still does not argue with a pad.
    let point = windows.iter().next().and_then(Window::physical_cursor_position);
    let under = point.and_then(|p| nodes.iter().find(|(_, node, at)| node.contains_point(**at, p)).map(|(item, ..)| *item));
    let moved = point.is_some() && *pointer != point && pointer.is_some();
    *pointer = point;

    if leaving.0.is_some() {
        return;
    }
    let before = *cursor;
    let mut next = before;
    if let Some(direction) = direction {
        next.step(direction);
    }
    let just = |button: G| pads.iter().any(|(_, pad, _)| pad.just_pressed(button));
    let clicked = mouse.just_pressed(MouseButton::Left) && under.is_some();
    if let Some(item) = under.filter(|_| moved || clicked) {
        next.put(item);
    }
    let mut say = None;
    let accept = clicked || just(G::South) || just(G::Start) || keys.any_just_pressed([K::Enter, K::NumpadEnter, K::Space]);
    let back = just(G::East) || mouse.just_pressed(MouseButton::Right) || keys.any_just_pressed([K::Escape, K::Backspace]);
    if keys.just_pressed(K::F11) {
        settings.shared.fullscreen = !settings.shared.fullscreen;
        say = Some(Happened::Changed);
    } else if accept {
        say = Some(match next.on {
            Item::Game(game) => {
                settings.last = game;
                Happened::Picked(game)
            }
            Item::Extra(Extra::Quit) => Happened::Quit,
            Item::Extra(Extra::Volume) => {
                settings.shared.volume = louder(settings.shared.volume);
                Happened::Changed
            }
            Item::Extra(Extra::Fullscreen) => {
                settings.shared.fullscreen = !settings.shared.fullscreen;
                Happened::Changed
            }
        });
    } else if back {
        // Once shows where the way out is, twice takes it.
        let quit = Item::Extra(Extra::Quit);
        say = Some(if next.on == quit { Happened::Quit } else { Happened::Back });
        next.put(quit);
    }
    if next != before {
        *cursor = next;
        say = say.or(Some(Happened::Moved));
    }
    let Some(say) = say else { return };
    happened.write(say);
    if let Device::Pad(pad) = device {
        let (strength, seconds) = if matches!(say, Happened::Picked(_)) { (0.5, 0.22) } else { (0.12, 0.04) };
        rumble::pulse(&mut shake, pad, strength, 1.0, seconds);
    }
    if matches!(say, Happened::Picked(_) | Happened::Quit) {
        leaving.0 = Some(say);
    }
    if settings.is_changed() && !settings.is_added() && !cfg!(test) {
        settings.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{input::InputPlugin, time::TimeUpdateStrategy};
    use std::time::Duration;

    #[test]
    fn everything_can_be_reached_and_left_again() {
        let mut c = Cursor::at(0);
        for game in 1..=GAMES.len() {
            c.step(Direction::Right);
            assert_eq!(c.on, Item::Game(game % GAMES.len()));
        }
        c.step(Direction::Left);
        let last = c.on;
        c.step(Direction::Down);
        for extra in EXTRAS {
            assert_eq!(c.on, Item::Extra(extra));
            c.step(Direction::Right);
        }
        c.step(Direction::Up);
        assert_eq!(c.on, last, "back to the game it came from");
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, InputPlugin, MenuPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .insert_resource(Cursor::at(0))
            .insert_resource(Settings::default());
        for _ in 0..6 {
            app.update();
        }
        app
    }

    /// Lets the menu look at a press made by hand. (In a whole frame the input plugin would
    /// have cleared it first.)
    fn see(app: &mut App) {
        app.world_mut().run_system_cached(choose).unwrap();
    }

    fn pad(app: &mut App, press: G) -> Entity {
        let mut pad = Gamepad::default();
        pad.digital_mut().press(press);
        let e = app.world_mut().spawn(pad).id();
        see(app);
        e
    }

    #[test]
    fn a_controller_alone_is_enough() {
        let mut app = app();
        let first = pad(&mut app, G::DPadRight);
        assert_eq!(app.world().resource::<Cursor>().on, Item::Game(1));
        assert_eq!(app.world().resource::<Hand>().device, Device::Pad(first));
        app.world_mut().despawn(first);
        pad(&mut app, G::East);
        assert_eq!(app.world().resource::<Cursor>().on, Item::Extra(Extra::Quit));
        assert!(app.world().resource::<Leaving>().0.is_none(), "one press must not quit");
        pad(&mut app, G::East);
        assert_eq!(app.world().resource::<Leaving>().0, Some(Happened::Quit));
    }

    #[test]
    fn a_tap_within_one_slow_frame_counts() {
        let mut app = app();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::ArrowRight);
        keys.release(KeyCode::ArrowRight);
        see(&mut app);
        assert_eq!(app.world().resource::<Cursor>().on, Item::Game(1));
    }

    #[test]
    fn the_keyboard_alone_is_enough_and_a_picked_game_stays_picked() {
        let mut app = app();
        let press = |app: &mut App, key: KeyCode| {
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
            see(app);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
        };
        press(&mut app, KeyCode::ArrowDown);
        assert_eq!(app.world().resource::<Cursor>().on, Item::Extra(Extra::Volume));
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::Escape);
        assert_eq!(app.world().resource::<Cursor>().on, Item::Extra(Extra::Quit));
        press(&mut app, KeyCode::ArrowUp);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.world().resource::<Leaving>().0, Some(Happened::Picked(0)));
        press(&mut app, KeyCode::ArrowRight);
        press(&mut app, KeyCode::Escape);
        assert_eq!((app.world().resource::<Leaving>().0, app.world().resource::<Cursor>().on), (Some(Happened::Picked(0)), Item::Game(0)));
    }
}
