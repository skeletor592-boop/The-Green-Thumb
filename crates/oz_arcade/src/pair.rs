//! Two machines in one test: the rules of a game run on a host and a guest who talk over real
//! sockets, without windows, and much faster than life.

use crate::{
    controls::{Menu, Play, Shakes},
    game::{Game, install},
    room::Room,
    save::{Profile, Settings},
};
use bevy::{ecs::system::RunSystemOnce, prelude::*};
use std::time::Duration;

pub struct Pair {
    pub host: World,
    pub guest: World,
    /// Seconds a frame.
    pub step: f32,
}

fn world(name: &str) -> World {
    let mut world = World::new();
    let mut settings = Settings::fresh();
    settings.name = name.into();
    world.insert_resource(settings);
    world.insert_resource(Room::default());
    world.init_resource::<Profile>();
    world.init_resource::<Menu>();
    world.init_resource::<Play>();
    world.init_resource::<Shakes>();
    world.init_resource::<Time>();
    world
}

impl Pair {
    /// Both in one room, set up by `dress` (which adds the game's resources), and a round begun.
    pub fn new(game: &'static Game, dress: impl Fn(&mut World)) -> Self {
        install(game);
        let mut pair = Self { host: world("HOST"), guest: world("GUEST"), step: 1.0 / 30.0 };
        dress(&mut pair.host);
        dress(&mut pair.guest);
        let port = pair.host.resource_scope(|w, mut room: Mut<Room>| {
            assert!(room.open(&mut w.resource_mut::<Settings>(), true));
            room.port().unwrap_or_default()
        });
        pair.guest.resource_scope(|w, mut room: Mut<Room>| room.join(&format!("127.0.0.1:{port}"), &mut w.resource_mut::<Settings>()));
        let setup = (game.pack)(&pair.host);
        pair.host.resource_mut::<Room>().set_up(setup.clone());
        pair.until(500, |_| {}, |p| p.guest.resource::<Room>().seats().len() == 2 && p.guest.resource::<Room>().setup() == setup);
        (game.unpack)(&mut pair.guest, &setup);
        pair.host.resource_mut::<Room>().start(0.5);
        pair.until(500, |_| {}, |p| p.guest.resource::<Room>().playing());
        pair
    }

    /// Runs `frame` on each until `done`; fails after so many frames.
    #[track_caller]
    pub fn until(&mut self, frames: u32, mut frame: impl FnMut(&mut World), done: impl Fn(&Self) -> bool) {
        for _ in 0..frames {
            for w in [&mut self.host, &mut self.guest] {
                w.resource_mut::<Time>().advance_by(Duration::from_secs_f32(self.step));
                w.resource_scope(|w, mut room: Mut<Room>| room.poll(self.step, w.resource::<Settings>()));
                frame(w);
            }
            if done(self) {
                return;
            }
            std::thread::sleep(Duration::from_micros(1500));
        }
        panic!("it never happened in {frames} frames");
    }
}

/// Runs one system of a game.
pub fn once<M>(world: &mut World, system: impl IntoSystem<(), (), M>) {
    if let Err(e) = world.run_system_once(system) {
        panic!("{e}");
    }
}
