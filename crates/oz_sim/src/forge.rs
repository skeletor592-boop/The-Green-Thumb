//! Forge: building a map together, live.
//!
//! The map being built is [`Forged`]. It starts from `Rules::forge` and every machine holds
//! the same copy: builders send [`ForgeOrder`]s, the authority checks and applies them, and
//! what changed goes out as [`Change`]s (the whole map to whoever joins). Collision and pads
//! follow at once, so a builder can walk about in what they just made.
//!
//! Builders fly as a WARDEN, a small drone nothing stops, or walk as their own robot to try
//! the place out.

use crate::{
    custom::pads::Pads,
    net::NetLink,
    player::{Player, PlayerInput, stance},
    session::{Map, Statics},
    state::{CommandEvent, FxEvent, PlayerCommand, Rules},
};
use bevy::prelude::*;
use oz_core::{
    collide::StaticWorld,
    forge::{ForgeMap, ForgeObject},
    synth::Sfx,
};
use oz_net::PeerId;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// What a player is walking about as ([`Player::form`]).
pub mod form {
    pub const ROBOT: u8 = 0;
    pub const WARDEN: u8 = 1;
}

/// How fast a WARDEN flies, and with SPRINT held, in metres a second.
pub const FLY_SPEED: f32 = 11.0;
pub const FLY_FAST: f32 = 30.0;
/// Most changes that can be taken back.
const HISTORY: usize = 200;
/// Most objects one order may change (a whole group moved or copied at once).
pub const GROUP_MAX: usize = 128;

/// Something a builder asks for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ForgeOrder {
    /// New objects (their ids are given out here).
    Place(Vec<ForgeObject>),
    /// Objects as they should now be, by id.
    Change(Vec<ForgeObject>),
    Remove(Vec<u16>),
    /// Takes back, or does again, this builder's own last change.
    Undo,
    Redo,
    /// Host: everything gone, or another map's objects in their place.
    Clear,
    Load(ForgeMap),
    Rename(String),
    /// Fly as a WARDEN, or walk.
    Fly(bool),
}

/// What every machine is told after an order went through.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Change {
    All(ForgeMap),
    Set(Vec<ForgeObject>),
    Gone(Vec<u16>),
    Name(String),
}

/// One change of one builder: each object before and after (`None`: it was not there).
struct Edit {
    by: u8,
    steps: Vec<(Option<ForgeObject>, Option<ForgeObject>)>,
}

/// The map being built.
#[derive(Resource)]
pub struct Forged {
    pub map: ForgeMap,
    /// Goes up with every change; what draws and collides follows it.
    pub version: u32,
    /// The world without any object.
    bare: StaticWorld,
    done: Vec<Edit>,
    undone: Vec<Edit>,
    outbox: Vec<Change>,
    greeted: Vec<PeerId>,
}

impl Forged {
    pub fn new(map: ForgeMap, bare: StaticWorld) -> Self {
        Self { map, version: 1, bare, done: Vec::new(), undone: Vec::new(), outbox: Vec::new(), greeted: Vec::new() }
    }

    /// Collision with everything in it.
    pub fn statics(&self) -> StaticWorld {
        let mut statics = self.bare.clone();
        self.map.add_solids(&mut statics);
        statics
    }

    /// Collision with everything but these objects (which a builder is moving).
    pub fn statics_without(&self, ids: &[u16]) -> StaticWorld {
        let mut statics = self.bare.clone();
        let rest = ForgeMap { objects: self.map.objects.iter().filter(|o| !ids.contains(&o.id)).copied().collect(), ..self.map.clone() };
        rest.add_solids(&mut statics);
        statics
    }

    /// Takes a change as it came from the host (or from an order that passed).
    pub fn take(&mut self, change: Change) {
        self.version = self.version.wrapping_add(1);
        match change {
            Change::All(map) => self.map = map.sane(),
            Change::Set(objects) => {
                for object in objects.into_iter().filter_map(ForgeObject::sane) {
                    match self.map.get_mut(object.id) {
                        Some(old) => *old = object,
                        None => self.map.objects.push(object),
                    }
                }
            }
            Change::Gone(ids) => self.map.objects.retain(|o| !ids.contains(&o.id)),
            Change::Name(name) => self.map.name = oz_core::forge::clean_title(&name),
        }
    }

    fn put(&mut self, change: Change) {
        self.outbox.push(change.clone());
        self.take(change);
    }

    fn steps(&mut self, steps: &[(Option<ForgeObject>, Option<ForgeObject>)]) {
        let set: Vec<ForgeObject> = steps.iter().filter_map(|(_, after)| *after).collect();
        let gone: Vec<u16> = steps.iter().filter(|(_, after)| after.is_none()).filter_map(|(before, _)| before.map(|o| o.id)).collect();
        if !gone.is_empty() {
            self.put(Change::Gone(gone));
        }
        if !set.is_empty() {
            self.put(Change::Set(set));
        }
    }

    fn remember(&mut self, by: u8, steps: Vec<(Option<ForgeObject>, Option<ForgeObject>)>) {
        self.undone.retain(|e| e.by != by);
        self.done.push(Edit { by, steps });
        if self.done.len() > HISTORY {
            self.done.remove(0);
        }
    }

    fn fits(&self, object: &ForgeObject) -> bool {
        let reach = self.map.recipe.half_extent - 4.0;
        let at = object.position();
        at.x.abs() <= reach && at.z.abs() <= reach
    }

    /// Carries out one order. `Err` says why not.
    pub fn order(&mut self, by: u8, order: ForgeOrder) -> Result<(), &'static str> {
        match order {
            ForgeOrder::Place(objects) => {
                let mut steps = Vec::new();
                let mut spent = self.map.spent();
                let mut next = self.map.free_id().ok_or("NO ROOM FOR MORE")?;
                for object in objects.into_iter().take(GROUP_MAX).filter_map(ForgeObject::sane) {
                    let cost = object.prop().map_or(0, |p| p.cost as u32);
                    if self.map.objects.len() + steps.len() >= oz_core::forge::MAX_OBJECTS || spent + cost > oz_core::forge::BUDGET {
                        if steps.is_empty() {
                            return Err("THE BUDGET IS SPENT");
                        }
                        break;
                    }
                    if !self.fits(&object) {
                        continue;
                    }
                    spent += cost;
                    steps.push((None, Some(ForgeObject { id: next, ..object })));
                    next = next.checked_add(1).ok_or("NO ROOM FOR MORE")?;
                }
                if steps.is_empty() {
                    return Err("OUTSIDE THE MAP");
                }
                self.steps(&steps);
                self.remember(by, steps);
            }
            ForgeOrder::Change(objects) => {
                let steps: Vec<_> = objects
                    .into_iter()
                    .take(GROUP_MAX)
                    .filter_map(ForgeObject::sane)
                    .filter(|o| self.fits(o))
                    .filter_map(|o| self.map.get(o.id).filter(|old| old.kind == o.kind && **old != o).map(|old| (Some(*old), Some(o))))
                    .collect();
                if !steps.is_empty() {
                    self.steps(&steps);
                    self.remember(by, steps);
                }
            }
            ForgeOrder::Remove(ids) => {
                let steps: Vec<_> = ids.iter().take(GROUP_MAX).filter_map(|id| self.map.get(*id)).map(|o| (Some(*o), None)).collect();
                if steps.is_empty() {
                    return Err("NOTHING THERE");
                }
                self.steps(&steps);
                self.remember(by, steps);
            }
            ForgeOrder::Undo => {
                let at = self.done.iter().rposition(|e| e.by == by).ok_or("NOTHING TO UNDO")?;
                let edit = self.done.remove(at);
                let back = self.turn_round(&edit.steps);
                if back.is_empty() {
                    return Err("SOMEONE CHANGED IT SINCE");
                }
                self.steps(&back);
                self.undone.push(edit);
            }
            ForgeOrder::Redo => {
                let at = self.undone.iter().rposition(|e| e.by == by).ok_or("NOTHING TO REDO")?;
                let edit = self.undone.remove(at);
                let forward: Vec<_> = edit.steps.iter().filter(|(before, _)| before.is_none_or(|b| self.map.get(b.id) == Some(&b))).filter(|(before, after)| before.is_some() || after.is_some_and(|a| self.map.get(a.id).is_none() && self.map.has_room(a.kind))).copied().collect();
                if forward.is_empty() {
                    return Err("SOMEONE CHANGED IT SINCE");
                }
                self.steps(&forward);
                self.done.push(edit);
            }
            ForgeOrder::Clear | ForgeOrder::Load(_) if by != 0 => return Err("ONLY THE HOST CAN DO THAT"),
            ForgeOrder::Clear => {
                self.done.clear();
                self.undone.clear();
                self.put(Change::All(ForgeMap { objects: Vec::new(), ..self.map.clone() }));
            }
            ForgeOrder::Load(map) => {
                self.done.clear();
                self.undone.clear();
                // The world stays the one everybody stands in.
                self.put(Change::All(ForgeMap { recipe: self.map.recipe, ..map }.sane()));
            }
            ForgeOrder::Rename(name) => self.put(Change::Name(name)),
            ForgeOrder::Fly(_) => {}
        }
        Ok(())
    }

    /// The steps that take an edit back, leaving out what someone else has changed since.
    fn turn_round(&self, steps: &[(Option<ForgeObject>, Option<ForgeObject>)]) -> Vec<(Option<ForgeObject>, Option<ForgeObject>)> {
        steps
            .iter()
            .filter(|(before, after)| match (before, after) {
                (_, Some(after)) => self.map.get(after.id) == Some(after),
                (Some(before), None) => self.map.get(before.id).is_none() && self.map.has_room(before.kind),
                _ => false,
            })
            .map(|(before, after)| (*after, *before))
            .collect()
    }
}

pub fn forging(rules: Option<Res<Rules>>) -> bool {
    rules.is_some_and(|rules| rules.forging)
}

/// The empty map to start from when the rules bring none.
pub fn starting_map(rules: &Rules) -> ForgeMap {
    rules.forge.as_deref().cloned().unwrap_or_else(|| ForgeMap::blank("UNTITLED", rules.recipe))
}

/// Authority: carries out the builders' orders.
pub fn run_forge(mut orders: MessageReader<CommandEvent>, mut forged: ResMut<Forged>, mut players: Query<(&mut Player, &mut Transform)>, statics: Res<Statics>, map: Res<Map>, mut fx: MessageWriter<FxEvent>) {
    for event in orders.read() {
        let PlayerCommand::Forge(order) = &event.command else { continue };
        let by = event.player;
        if let ForgeOrder::Fly(fly) = order {
            if let Some((mut player, mut transform)) = players.iter_mut().find(|(p, _)| p.id == by) {
                player.form = if *fly { form::WARDEN } else { form::ROBOT };
                if !*fly {
                    // Down as a robot: never inside something, so up until there is room.
                    let at = transform.translation;
                    let mut feet = at.y.max(map.height(at.x, at.z));
                    for _ in 0..80 {
                        if !statics.blocked(at.x, at.z, feet, 1.9, 0.35) {
                            break;
                        }
                        feet += 0.5;
                    }
                    if feet != at.y {
                        transform.translation.y = feet;
                    }
                }
                fx.write(FxEvent::Cue { to: by, sfx: Sfx::Swap });
            }
            continue;
        }
        let big = matches!(order, ForgeOrder::Clear | ForgeOrder::Load(_));
        match forged.order(by, order.clone()) {
            Ok(()) => {
                let sfx = match order {
                    ForgeOrder::Place(_) => Sfx::Build,
                    ForgeOrder::Remove(_) | ForgeOrder::Clear => Sfx::Swap,
                    _ => Sfx::UiAccept,
                };
                fx.write(FxEvent::Cue { to: by, sfx });
                if big {
                    fx.write(FxEvent::notice(if matches!(order, ForgeOrder::Clear) { "THE MAP WAS CLEARED" } else { "ANOTHER MAP WAS LOADED" }));
                }
            }
            Err(why) => {
                fx.write(FxEvent::tell(by, why));
                fx.write(FxEvent::Cue { to: by, sfx: Sfx::UiDeny });
            }
        }
    }
}

/// Every machine: collision and pads follow the map.
pub fn follow_changes(forged: Res<Forged>, mut statics: ResMut<Statics>, mut commands: Commands, mut seen: Local<u32>) {
    if *seen == forged.version && !forged.is_added() {
        return;
    }
    *seen = forged.version;
    statics.0 = Arc::new(forged.statics());
    commands.insert_resource(Pads::read(&forged.map, true));
}

/// Authority: tells everyone what changed, and newcomers everything.
pub fn send_changes(mut forged: ResMut<Forged>, mut link: ResMut<NetLink>) {
    let forged = forged.bypass_change_detection();
    let NetLink::Host(link) = &mut *link else {
        forged.outbox.clear();
        return;
    };
    forged.greeted.retain(|p| link.seated(p));
    for change in std::mem::take(&mut forged.outbox) {
        for peer in &forged.greeted {
            link.send_forge(*peer, change.clone());
        }
    }
    for peer in link.everyone() {
        if !forged.greeted.contains(&peer) {
            forged.greeted.push(peer);
            link.send_forge(peer, Change::All(forged.map.clone()));
        }
    }
}

/// Flies a WARDEN one frame: where it looks is where it goes, JUMP rises, crouching sinks,
/// and it glides to a stop.
pub fn fly(at: Vec3, input: &PlayerInput, push: &mut Vec3, fast: bool, dt: f32) -> Vec3 {
    let wish = input.movement.clamp_length_max(1.0);
    let look = Quat::from_euler(EulerRot::YXZ, input.yaw, input.pitch, 0.0);
    let rise = input.held(crate::player::buttons::JUMP) as i8 as f32 - (input.stance == stance::CROUCH) as i8 as f32;
    let want = (look * Vec3::new(wish.x, 0.0, -wish.y) + Vec3::Y * rise).clamp_length_max(1.0) * if fast { FLY_FAST } else { FLY_SPEED };
    *push += (want - *push) * (1.0 - (-9.0 * dt).exp());
    at + *push * dt
}
