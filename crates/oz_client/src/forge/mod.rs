//! Forge on this machine: the builder's hands. What is looked at, held and marked, and what
//! each button does with it; the map itself and everyone's changes are `oz_sim::forge`.
//!
//! | Does                  | Keyboard / mouse      | Gamepad           |
//! |-----------------------|-----------------------|-------------------|
//! | Fly                   | WASD, Space, C, Shift | stick, A, B, L3   |
//! | Take / place          | fire                  | RT                |
//! | Drop it / its settings| aim                   | LT                |
//! | Props                 | use, or Tab           | X                 |
//! | Copy                  | reload                | LB                |
//! | Delete                | gear, or Delete       | RB                |
//! | Turn                  | cover / melee (Q / E) | D-pad left, right |
//! | Nearer / farther      | wheel                 | D-pad up, down    |
//! | Mark for a group      | scope zoom            | Back              |
//! | Undo / redo           | Z / Y                 | R3 / map menu     |
//! | Walk / fly            | V                     | Y                 |
//! | Map menu              | Esc                   | Start             |
//!
//! Drawing is in [`draw`], the flying body in [`warden`], the screens in [`menus`], the lines
//! over the picture in [`overlay`], files in [`files`].

pub mod draw;
pub mod files;
pub mod menus;
pub mod overlay;
pub mod warden;

use crate::{
    ClientSet,
    fx::PlaySfx,
    input::Controls,
    ui::{Screen, UiDirty},
};
use bevy::prelude::*;
use oz_core::{
    collide::StaticWorld,
    forge::{FULL_SIZE, ForgeObject, QUARTER, TURNS, turned},
    synth::Sfx,
};
use oz_sim::{
    forge::{ForgeOrder, Forged, GROUP_MAX, form, forging},
    prelude::*,
};

/// How near and how far a held object can be, in metres.
const NEAR: f32 = 2.0;
const FAR: f32 = 45.0;
/// How far away something can be taken.
const SIGHT: f32 = 90.0;
/// Grid steps, in metres.
pub const SNAPS: [f32; 6] = [0.05, 0.25, 0.5, 1.0, 2.0, 4.0];
/// Turning steps, in [`TURNS`]ths of a circle.
pub const TURN_STEPS: [u8; 4] = [1, 2, 3, 6];
/// Seconds between copies of the map kept for safety.
const KEEP_EVERY: f32 = 45.0;

/// What a menu or a settings row asks of the editor.
#[derive(Clone, Debug, PartialEq)]
pub enum ForgeAct {
    /// Open this shelf of the prop menu.
    Shelf(u8),
    /// Take this prop in hand.
    Pick(u16),
    /// Change a setting of the object(s) at hand.
    Tune(Knob, i8),
    Copy,
    Delete,
    /// Where its settings were opened: take it to move it.
    Move,
    Unmark,
    Snap(i8),
    TurnStep(i8),
    Undo,
    Redo,
    /// Remove everything (asks once more).
    Clear,
    Save,
    Rename,
    /// Try the map in a custom game.
    Play,
    /// Forge from the main menu: whether friends can join.
    Online,
    /// An empty map on this world (an index into `menus::BASES`).
    New(u8),
    /// Open the map at this place in the library.
    Open(u16),
    /// The lobby: back to the maps that come with the game.
    NoMap,
    /// The lobby: work on the map (or a new one) in Forge.
    Edit,
}

/// A setting of an object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
    Paint,
    Size,
    Turn,
    Team,
    Channel,
    Gives,
    Power,
    Timer,
    Side,
    Height,
    Depth,
}

/// A press on something that cannot be taken back has to be made twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sure {
    Clear,
    Replace,
}

/// What is in the builder's hands.
#[derive(Clone, Debug, Default, PartialEq)]
enum Hands {
    #[default]
    Empty,
    /// New objects: each press places another.
    New,
    /// Objects of the map on their way somewhere else.
    Moving,
}

#[derive(Resource)]
pub struct Editor {
    /// What was placed last, with its settings: the next one starts like it.
    pub brush: ForgeObject,
    hands: Hands,
    /// What is held, as it was when taken, and the point it is held by.
    held: Vec<ForgeObject>,
    grip: Vec3,
    turn: u8,
    /// Where the grip is now.
    at: Vec3,
    pub reach: f32,
    pub fits: bool,
    pub looked: Option<u16>,
    pub marked: Vec<u16>,
    pub snap: usize,
    pub turn_step: usize,
    pub shelf: usize,
    /// The objects whose settings are open.
    pub tuning: Vec<u16>,
    pub sure: Option<Sure>,
    /// Changed since it was last saved, and under which name that was.
    pub unsaved: bool,
    pub saved_as: Option<String>,
    /// The main menu's choice: open to friends.
    pub online: bool,
    /// Moved objects stay drawn where they were put until the host agrees: (version, seconds).
    settling: Option<(u32, f32)>,
    /// Collision without what is being moved, for the version it was made from.
    others: Option<(u32, StaticWorld)>,
    seen: u32,
    since_kept: f32,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            brush: ForgeObject::new(oz_core::forge::prop("block_4x4x4").unwrap_or(0), Vec3::ZERO),
            hands: Hands::Empty,
            held: Vec::new(),
            grip: Vec3::ZERO,
            turn: 0,
            at: Vec3::ZERO,
            reach: 12.0,
            fits: true,
            looked: None,
            marked: Vec::new(),
            snap: 2,
            turn_step: 1,
            shelf: 0,
            tuning: Vec::new(),
            sure: None,
            unsaved: false,
            saved_as: None,
            online: false,
            settling: None,
            others: None,
            seen: 0,
            since_kept: 0.0,
        }
    }
}

impl Editor {
    pub fn idle(&self) -> bool {
        self.hands == Hands::Empty
    }

    /// Objects not to be drawn where the map has them.
    pub fn away(&self) -> Vec<u16> {
        if self.hands == Hands::Moving || self.settling.is_some() { self.held.iter().map(|o| o.id).collect() } else { Vec::new() }
    }

    /// What is held, as it would stand if placed now.
    pub fn ghosts(&self) -> Vec<ForgeObject> {
        if self.idle() && self.settling.is_none() {
            return Vec::new();
        }
        self.held.iter().map(|o| self.placed(o)).collect()
    }

    fn placed(&self, object: &ForgeObject) -> ForgeObject {
        let mut out = *object;
        out.place(self.at + turned(object.position() - self.grip, self.turn));
        out.turn = (object.turn + self.turn) % TURNS;
        out
    }

    /// New objects like these, held by the middle of their feet.
    pub fn hold_new(&mut self, objects: Vec<ForgeObject>) {
        self.take(objects);
        self.hands = Hands::New;
    }

    /// What is held is the map's own, on its way somewhere else.
    pub fn hold_moving(&mut self) {
        self.hands = Hands::Moving;
        self.others = None;
    }

    fn take(&mut self, objects: Vec<ForgeObject>) {
        let n = objects.len().max(1) as f32;
        let middle = objects.iter().map(ForgeObject::position).sum::<Vec3>() / n;
        let foot = objects.iter().map(|o| o.position().y).fold(f32::MAX, f32::min);
        self.grip = if objects.len() == 1 { objects[0].position() } else { Vec3::new(middle.x, foot, middle.z) };
        self.held = objects;
        self.turn = 0;
        self.settling = None;
        self.others = None;
    }

    fn let_go(&mut self) {
        self.hands = Hands::Empty;
        self.held.clear();
        self.others = None;
    }

    /// Turning goes in quarters when anything held needs square corners.
    fn turning(&self) -> u8 {
        let square = self.held.iter().any(|o| o.prop().is_some_and(|p| p.square));
        if square { QUARTER } else { TURN_STEPS[self.turn_step.min(TURN_STEPS.len() - 1)] }
    }

    /// Half the size of everything held, round the grip.
    fn extent(&self) -> (Vec3, Vec3) {
        let (mut low, mut high) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for object in &self.held {
            let (c, h) = object.bounds();
            low = low.min(c - h);
            high = high.max(c + h);
        }
        if low.x > high.x { (Vec3::ZERO, Vec3::ZERO) } else { (low - self.grip, high - self.grip) }
    }
}

/// Buttons as the editor reads them; `input` fills these while a WARDEN is flown.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ForgeKeys {
    pub take: bool,
    pub drop: bool,
    pub props: bool,
    pub copy: bool,
    pub delete: bool,
    pub turn: i8,
    pub reach: i8,
    pub mark: bool,
    pub undo: bool,
    pub redo: bool,
    /// Walk, or fly again (also read while walking).
    pub walk: bool,
}

pub struct ForgePlugin;

impl Plugin for ForgePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Editor>()
            .init_resource::<draw::Looks>()
            .init_resource::<draw::Drawn>()
            .init_resource::<menus::ListPage>()
            .insert_resource(files::Library::read())
            .add_systems(Startup, draw::mix_tints)
            .add_systems(OnEnter(MatchPhase::Active), (draw::dress_map, open_editor))
            .add_systems(OnExit(MatchPhase::Active), close_editor)
            .add_systems(Update, menus::actions.in_set(ClientSet::Input).after(crate::menu::MenuActions).before(crate::input::DrivePlayer))
            .add_systems(Update, build.in_set(ClientSet::Input).after(crate::input::DrivePlayer).run_if(in_state(MatchPhase::Active)).run_if(forging))
            .add_systems(
                Update,
                (draw::follow_map, draw::ghosts, draw::frames, draw::preview, keep_safe, overlay::update)
                    .in_set(ClientSet::Present)
                    .after(crate::view::FollowPlayer)
                    .run_if(in_state(MatchPhase::Active))
                    .run_if(forging),
            )
            .add_systems(OnEnter(MatchPhase::Active), overlay::spawn.run_if(forging))
            .add_systems(Startup, warden::bake.after(crate::avatar::bake_robots))
            .add_systems(Update, warden::dress.in_set(ClientSet::Present).run_if(in_state(MatchPhase::Active)));
    }
}

/// A new session: empty hands, but the grid and the last prop stay as they were.
fn open_editor(mut editor: ResMut<Editor>, rules: Res<Rules>) {
    if !rules.forging {
        return;
    }
    let name = rules.forge.as_ref().map(|m| m.name.clone());
    *editor = Editor { brush: editor.brush, snap: editor.snap, turn_step: editor.turn_step, shelf: editor.shelf, online: editor.online, saved_as: name, ..default() };
}

fn close_editor(editor: Res<Editor>, forged: Option<Res<Forged>>, rules: Option<Res<Rules>>, mut library: ResMut<files::Library>) {
    if let (Some(forged), true) = (forged, rules.is_some_and(|r| r.forging) && editor.unsaved) {
        files::keep_last(&forged.map);
        library.refresh();
    }
}

fn keep_safe(time: Res<Time<Real>>, mut editor: ResMut<Editor>, forged: Res<Forged>) {
    editor.since_kept += time.delta_secs();
    if editor.since_kept > KEEP_EVERY && editor.unsaved {
        editor.since_kept = 0.0;
        files::keep_last(&forged.map);
    }
}

/// Where a ray first enters a box, if it starts outside it.
fn ray_box(from: Vec3, dir: Vec3, center: Vec3, half: Vec3) -> Option<f32> {
    let inverse = dir.recip();
    let (a, b) = ((center - half - from) * inverse, (center + half - from) * inverse);
    let (enter, leave) = (a.min(b).max_element(), a.max(b).min_element());
    (enter > 0.0 && enter <= leave).then_some(enter)
}

/// The object a ray meets first, within `max`.
pub fn object_on(objects: &[ForgeObject], from: Vec3, dir: Vec3, max: f32) -> Option<(f32, u16)> {
    let mut best: Option<(f32, u16)> = None;
    for object in objects {
        let limit = best.map_or(max, |(d, _)| d);
        let (center, half) = object.bounds();
        let inside = (from - center).abs().cmple(half).all();
        if !inside && ray_box(from, dir, center, half).is_none_or(|d| d > limit) {
            continue;
        }
        // By what can be touched; what cannot be touched at all, by its outline.
        let shape = object.shape();
        let hit = if shape.boxes.is_empty() {
            ray_box(from, dir, center, half)
        } else {
            shape.boxes.iter().filter_map(|(b, _)| ray_box(from, dir, b.center, b.half + 0.02)).min_by(f32::total_cmp)
        };
        if let Some(d) = hit.filter(|d| *d < limit) {
            best = Some((d, object.id));
        }
    }
    best
}

/// Where something of this extent (`low` and `high` round its grip) goes when held along a
/// ray: on the ground or on top of what is looked at, against its side or under it, or out in
/// the air at arm's length.
fn rest(statics: &StaticWorld, map: &oz_core::worldgen::World, from: Vec3, dir: Vec3, reach: f32, (low, high): (Vec3, Vec3), snap: f32) -> Vec3 {
    let grid = |v: f32| (v / snap).round() * snap;
    let ground = map.raycast(from, dir, reach);
    let hit = statics.raycast(from, dir, reach).filter(|(d, _)| *d < ground);
    if let Some((d, index)) = hit
        && let Some(b) = statics.aabb(index)
    {
        let p = from + dir * d;
        let off = (p - b.center) / b.half.max(Vec3::splat(1e-3));
        let side = off.abs();
        if side.y >= side.x.max(side.z) {
            let y = if off.y > 0.0 { b.center.y + b.half.y - low.y } else { b.center.y - b.half.y - high.y };
            return Vec3::new(grid(p.x), y, grid(p.z));
        }
        // Against a wall: touching it, level with where you look, never under the floor.
        let floor = map.height(p.x, p.z) - low.y;
        let y = grid(p.y - (low.y + high.y) * 0.5).max(floor.min(p.y));
        return if side.x > side.z {
            let x = if off.x > 0.0 { b.center.x + b.half.x - low.x } else { b.center.x - b.half.x - high.x };
            Vec3::new(x, y, grid(p.z))
        } else {
            let z = if off.z > 0.0 { b.center.z + b.half.z - low.z } else { b.center.z - b.half.z - high.z };
            Vec3::new(grid(p.x), y, z)
        };
    }
    let p = from + dir * ground.min(reach);
    let (x, z) = (grid(p.x), grid(p.z));
    let floor = map.height(x, z).max(map.water.min(p.y)) - low.y;
    if ground < reach {
        return Vec3::new(x, map.height(x, z) - low.y, z);
    }
    Vec3::new(x, grid(p.y - (low.y + high.y) * 0.5).max(floor), z)
}

/// The builder's hands: everything done in the world itself.
#[allow(clippy::too_many_arguments)]
fn build(
    time: Res<Time<Real>>,
    controls: Res<Controls>,
    mut screen: ResMut<Screen>,
    mut editor: ResMut<Editor>,
    forged: Res<Forged>,
    map: Res<Map>,
    players: Query<(&Player, &Transform, &PlayerInput), With<LocalPlayer>>,
    mut orders: MessageWriter<CommandEvent>,
    mut sounds: MessageWriter<PlaySfx>,
    mut dirty: ResMut<UiDirty>,
) {
    let Ok((me, body, input)) = players.single() else { return };
    let editor = &mut *editor;
    if editor.seen != forged.version {
        if editor.seen != 0 {
            editor.unsaved = true;
        }
        editor.seen = forged.version;
        editor.others = None;
        editor.marked.retain(|id| forged.map.get(*id).is_some());
        editor.tuning.retain(|id| forged.map.get(*id).is_some());
        // Someone else deleted what we are moving.
        if editor.hands == Hands::Moving {
            editor.held.retain(|o| forged.map.get(o.id).is_some());
            if editor.held.is_empty() {
                editor.let_go();
            }
        }
        dirty.0 |= matches!(*screen, Screen::Tune | Screen::Site | Screen::Props);
    }
    if let Some((version, left)) = &mut editor.settling {
        *left -= time.delta_secs();
        if *version != forged.version || *left <= 0.0 {
            editor.settling = None;
            if editor.idle() {
                editor.held.clear();
            }
        }
    }
    let mut send = |order: ForgeOrder| {
        orders.write(CommandEvent { player: me.id, command: PlayerCommand::Forge(order) });
    };
    let keys = controls.forge;
    if *screen != Screen::None {
        return;
    }
    if keys.walk {
        if editor.hands == Hands::Moving {
            editor.let_go();
        }
        send(ForgeOrder::Fly(me.form != form::WARDEN));
        return;
    }
    if me.form != form::WARDEN {
        editor.looked = None;
        if !editor.idle() {
            editor.let_go();
        }
        return;
    }
    let from = body.translation + Vec3::Y * oz_sim::player::stance::eye(oz_sim::player::stance::STAND);
    let dir = input.aim_dir();
    editor.sure = None;

    if keys.props {
        *screen = Screen::Props;
        return;
    }
    if keys.undo {
        send(ForgeOrder::Undo);
    }
    if keys.redo {
        send(ForgeOrder::Redo);
    }
    if keys.reach != 0 {
        editor.reach = (editor.reach * 1.14f32.powi(keys.reach as i32)).clamp(NEAR, FAR);
    }

    if editor.idle() {
        // (What was put down a moment ago waits for the host; everything else goes on.)
        let sight = map.raycast(from, dir, SIGHT) + 0.5;
        let looked = object_on(&forged.map.objects, from, dir, sight).map(|(_, id)| id);
        if looked.is_some() && looked != editor.looked {
            sounds.write(PlaySfx::ui(Sfx::UiMove).quiet(0.25));
        }
        editor.looked = looked;
        let at_hand: Vec<u16> = match looked {
            Some(id) if !editor.marked.contains(&id) => vec![id],
            None if editor.marked.is_empty() => Vec::new(),
            _ => editor.marked.clone(),
        };
        let objects = || at_hand.iter().filter_map(|id| forged.map.get(*id)).copied().collect::<Vec<_>>();
        if keys.mark && let Some(id) = looked {
            if let Some(i) = editor.marked.iter().position(|m| *m == id) {
                editor.marked.remove(i);
            } else if editor.marked.len() < GROUP_MAX {
                editor.marked.push(id);
            }
            sounds.write(PlaySfx::ui(Sfx::UiAccept));
        } else if keys.mark {
            editor.marked.clear();
            sounds.write(PlaySfx::ui(Sfx::UiMove));
        }
        if keys.take {
            let objects = objects();
            if objects.is_empty() {
                // Nothing there: more of what was placed last.
                let brush = editor.brush;
                editor.hold_new(vec![brush]);
            } else {
                let near = objects.iter().map(|o| o.position().distance(from)).fold(f32::MAX, f32::min);
                editor.reach = near.clamp(NEAR, FAR);
                editor.take(objects);
                editor.hands = Hands::Moving;
            }
            editor.looked = None;
            sounds.write(PlaySfx::ui(Sfx::Swap).quiet(0.7));
        } else if keys.copy && !at_hand.is_empty() {
            let copies = objects();
            editor.hold_new(copies);
            editor.looked = None;
            sounds.write(PlaySfx::ui(Sfx::Swap).quiet(0.7));
        } else if keys.delete && !at_hand.is_empty() {
            editor.marked.clear();
            editor.looked = None;
            send(ForgeOrder::Remove(at_hand));
        } else if keys.drop && !at_hand.is_empty() {
            editor.tuning = at_hand;
            *screen = Screen::Tune;
        } else if keys.turn != 0 && !at_hand.is_empty() {
            // Turned where it stands.
            editor.take(objects());
            editor.at = editor.grip;
            let step = editor.turning() as i32 * keys.turn as i32;
            editor.turn = step.rem_euclid(TURNS as i32) as u8;
            let turned: Vec<ForgeObject> = editor.held.iter().map(|o| editor.placed(o)).collect();
            editor.held.clear();
            send(ForgeOrder::Change(turned));
        }
        if editor.idle() {
            return;
        }
    }

    if keys.turn != 0 {
        let step = editor.turning() as i32 * keys.turn as i32;
        editor.turn = (editor.turn as i32 + step).rem_euclid(TURNS as i32) as u8;
        sounds.write(PlaySfx::ui(Sfx::UiMove).quiet(0.6));
    }
    if editor.others.as_ref().is_none_or(|(version, _)| *version != forged.version) {
        let away = editor.away();
        editor.others = Some((forged.version, forged.statics_without(&away)));
    }
    // Its extent as it is turned now.
    let extent = {
        let grip = editor.grip;
        let held = editor.held.clone();
        editor.at = grip;
        editor.held = held.iter().map(|o| editor.placed(o)).collect();
        let extent = editor.extent();
        editor.held = held;
        extent
    };
    if let Some((_, statics)) = &editor.others {
        editor.at = rest(statics, &map, from, dir, editor.reach, extent, SNAPS[editor.snap.min(SNAPS.len() - 1)]);
    }
    let edge = map.recipe.half_extent - 4.0;
    let inside = editor.ghosts().iter().all(|o| {
        let p = o.position();
        p.x.abs() <= edge && p.z.abs() <= edge
    });
    let cost: u32 = editor.held.iter().filter_map(ForgeObject::prop).map(|p| p.cost as u32).sum();
    let room = editor.hands == Hands::Moving || forged.map.spent() + cost <= oz_core::forge::BUDGET && forged.map.objects.len() + editor.held.len() <= oz_core::forge::MAX_OBJECTS;
    editor.fits = inside && room;

    if keys.drop {
        editor.let_go();
        sounds.write(PlaySfx::ui(Sfx::UiMove));
    } else if keys.delete {
        if editor.hands == Hands::Moving {
            send(ForgeOrder::Remove(editor.held.iter().map(|o| o.id).collect()));
            editor.marked.clear();
        }
        editor.let_go();
    } else if keys.take || keys.copy {
        if !editor.fits {
            sounds.write(PlaySfx::ui(Sfx::UiDeny));
            return;
        }
        let ghosts = editor.ghosts();
        if editor.hands == Hands::Moving {
            send(ForgeOrder::Change(ghosts));
            editor.hands = Hands::Empty;
            editor.settling = Some((forged.version, 0.6));
        } else {
            if let [one] = ghosts[..] {
                editor.brush = ForgeObject { id: 0, ..one };
                // The next race gate or the way back of a teleporter follows by itself.
                if one.prop().is_some_and(|p| p.role == oz_core::forge::Role::Checkpoint) {
                    let next = (one.channel + 1).min(oz_core::forge::CHANNELS - 1);
                    editor.held[0].channel = next;
                    editor.brush.channel = next;
                }
            }
            send(ForgeOrder::Place(ghosts));
        }
        editor.others = None;
    }
}

/// The settings of a fresh prop from the menu: as it comes, but painted like nothing else.
pub fn fresh(kind: u16) -> ForgeObject {
    ForgeObject { size: FULL_SIZE, ..ForgeObject::new(kind, Vec3::ZERO) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oz_core::forge::prop;

    fn object(id: &str, at: Vec3) -> ForgeObject {
        ForgeObject { id: 1, ..ForgeObject::new(prop(id).expect("a prop"), at) }
    }

    #[test]
    fn looking_through_an_open_gate_does_not_catch_the_gate() {
        // An arch has nothing in its middle: what stands behind it is what is looked at.
        let arch = object("arch", Vec3::new(0.0, 0.0, -10.0));
        let behind = ForgeObject { id: 2, ..object("block_2x2x2", Vec3::new(0.0, 0.0, -20.0)) };
        let hit = object_on(&[arch, behind], Vec3::new(0.0, 1.0, 0.0), Vec3::NEG_Z, 60.0);
        assert_eq!(hit.map(|(_, id)| id), Some(2));
        // From inside a hut, the hut is found by its walls, not at once.
        let hut = object("hut", Vec3::ZERO);
        let (d, _) = object_on(&[hut], Vec3::new(0.0, 1.5, 0.0), Vec3::X, 60.0).expect("a wall");
        assert!(d > 0.5, "{d}");
    }

    #[test]
    fn a_group_turns_round_its_middle_and_keeps_its_shape() {
        let mut editor = Editor::default();
        editor.hold_new(vec![object("block_1x1x1", Vec3::new(0.0, 0.0, 0.0)), object("block_1x1x1", Vec3::new(4.0, 2.0, 0.0))]);
        editor.at = Vec3::new(10.0, 1.0, 10.0);
        editor.turn = QUARTER;
        let g = editor.ghosts();
        assert!((g[0].position() - Vec3::new(10.0, 1.0, 12.0)).length() < 0.01, "{}", g[0].position());
        assert!((g[1].position() - Vec3::new(10.0, 3.0, 8.0)).length() < 0.01, "{}", g[1].position());
        assert!(editor.away().is_empty(), "copies hide nothing");
    }

    #[test]
    fn held_things_rest_on_against_and_under_what_is_there() {
        let world = oz_core::worldgen::World::generate(oz_core::forge::canvas(oz_core::worldgen::Layout::ProvingField));
        let mut statics = world.statics();
        statics.add(oz_core::collide::Aabb::new(Vec3::new(0.0, 4.0, -10.0), Vec3::new(2.0, 1.0, 2.0)));
        let extent = (Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 1.0, 0.5));
        let at = |from: Vec3, to: Vec3| rest(&statics, &world, from, (to - from).normalize(), 30.0, extent, 0.5);
        // On top, against the near side, underneath.
        assert!((at(Vec3::new(0.0, 12.0, -4.0), Vec3::new(0.0, 5.0, -10.0)).y - 5.0).abs() < 1e-3);
        assert!((at(Vec3::new(0.0, 4.0, 0.0), Vec3::new(0.0, 4.0, -10.0)).z - -7.5).abs() < 1e-3);
        assert!((at(Vec3::new(0.0, 0.5, -9.0), Vec3::new(0.0, 3.0, -10.0)).y - 2.0).abs() < 1e-3);
        // On the ground, and out in the air.
        let floor = at(Vec3::new(20.0, 5.0, 20.0), Vec3::new(22.0, 0.0, 22.0));
        assert!((floor.y - world.height(floor.x, floor.z)).abs() < 0.05);
        assert!(at(Vec3::new(20.0, 5.0, 20.0), Vec3::new(21.0, 30.0, 20.0)).y > 20.0);
    }
}
