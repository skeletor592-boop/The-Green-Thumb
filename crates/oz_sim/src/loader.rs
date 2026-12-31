//! Builds worlds off the main thread, so changing the map or the mode never freezes the
//! screen: the lobby (or the results) stays up and running until the next world is ready.
//!
//! Only windowed clients ask for it ([`WorldLoader::background`]); dedicated servers and
//! tests build in place, which keeps them deterministic frame by frame.

use crate::state::{MatchState, Rules};
use bevy::prelude::*;
use oz_core::worldgen::{World as GameMap, WorldRecipe};
use std::sync::{Arc, Mutex, mpsc};
use crate::{nav::Nav, war::crew::Roads};
use oz_core::collide::StaticWorld;

#[derive(Resource, Default)]
pub struct WorldLoader {
    enabled: bool,
    job: Option<(WorldRecipe, Mutex<mpsc::Receiver<(Arc<GameMap>, Option<Ways>)>>)>,
    ready: Option<(WorldRecipe, Arc<GameMap>)>,
    /// For the last world built, or left.
    ways: Option<(Arc<GameMap>, Ways)>,
}

/// How to get about a world: worked out along with it, as on the largest maps that takes
/// longer than the world itself.
struct Ways {
    statics: Option<StaticWorld>,
    nav: Option<Nav>,
    roads: Option<Roads>,
}

impl Ways {
    fn of(map: &GameMap) -> Self {
        let statics = map.statics();
        let nav = Nav::build(map, &statics);
        let roads = map.war.is_some().then(|| Roads::survey(map, &statics));
        Self { statics: Some(statics), nav: Some(nav), roads }
    }
}

impl WorldLoader {
    pub fn background() -> Self {
        Self { enabled: true, ..default() }
    }

    /// Is this world still being built? Starts it if nothing else is under way. Always false
    /// without background loading: the caller builds it itself.
    pub fn loading(&mut self, recipe: &WorldRecipe) -> bool {
        if !self.enabled || self.has(recipe) {
            return false;
        }
        if let Some((built, receiver)) = &self.job {
            let result = receiver.lock().expect("one reader").try_recv();
            match result {
                Ok((world, ways)) => {
                    self.ways = ways.map(|ways| (world.clone(), ways));
                    self.ready = Some((*built, world));
                    self.job = None;
                }
                Err(mpsc::TryRecvError::Empty) => return true,
                // The builder died: leave it to the caller, who will show the error.
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.job = None;
                    return false;
                }
            }
            if self.has(recipe) {
                return false;
            }
        }
        self.ways = None;
        let (sender, receiver) = mpsc::channel();
        let wanted = *recipe;
        let started = std::thread::Builder::new().name("world builder".into()).spawn(move || {
            let world = GameMap::generate(wanted);
            // The slow part of drawing it, too.
            world.drawn();
            // Only the maps in the open: indoors the bots' ways depend on the mode's furniture.
            let ways = world.war.is_some().then(|| Ways::of(&world));
            let _ = sender.send((Arc::new(world), ways));
        });
        if started.is_err() {
            return false;
        }
        self.job = Some((wanted, Mutex::new(receiver)));
        true
    }

    fn has(&self, recipe: &WorldRecipe) -> bool {
        self.ready.as_ref().is_some_and(|(built, _)| built == recipe)
    }

    /// The collision and the paths of this world, if they were worked out with it.
    pub fn take_ways(&mut self, map: &Arc<GameMap>) -> (Option<StaticWorld>, Option<Nav>) {
        match &mut self.ways {
            Some((of, ways)) if Arc::ptr_eq(of, map) => (ways.statics.take(), ways.nav.take()),
            _ => (None, None),
        }
    }

    pub fn take_roads(&mut self, map: &Arc<GameMap>) -> Option<Roads> {
        self.ways.as_mut().filter(|(of, _)| Arc::ptr_eq(of, map)).and_then(|(_, ways)| ways.roads.take())
    }

    /// The match is over; the next is quite likely on the same ground.
    pub fn keep_nav(&mut self, map: &Arc<GameMap>, mut nav: Nav) {
        if self.enabled && map.war.is_some() {
            nav.shut_off(Vec::new());
            self.ways = Some((map.clone(), Ways { statics: None, nav: Some(nav), roads: None }));
        }
    }

    /// The finished world, if this is the one that was built.
    pub fn take(&mut self, recipe: &WorldRecipe) -> Option<Arc<GameMap>> {
        if self.has(recipe) { self.ready.take().map(|(_, world)| world) } else { None }
    }
}

/// While the host is still choosing, the chosen map is already being built: START is instant.
pub fn build_ahead(mut loader: ResMut<WorldLoader>, rules: Res<Rules>, state: Res<MatchState>) {
    if let Some(chosen) = &state.lobby_rules
        && chosen.recipe != rules.recipe
    {
        loader.loading(&chosen.recipe);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oz_core::worldgen::Biome;

    #[test]
    fn a_world_built_in_the_background_is_the_same_world() {
        let recipe = WorldRecipe::archipelago(3, Biome::ALL[0]);
        assert!(!WorldLoader::default().loading(&recipe), "off by default");
        let mut loader = WorldLoader::background();
        for _ in 0..2000 {
            if !loader.loading(&recipe) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(loader.take(&WorldRecipe::archipelago(4, Biome::ALL[0])).is_none());
        let built = loader.take(&recipe).expect("ready");
        assert_eq!(built.props.len(), GameMap::generate(recipe).props.len());
        assert!(loader.take(&recipe).is_none(), "handed over once");
    }
}
