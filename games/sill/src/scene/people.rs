//! The other people in the house: walking, reaching, and what they do with what is in their hands.
//! Everything here follows from what is heard of them (`play::Body`), so all see the same.

use super::{InHand, Kit, mesh, tools, water::has_hose, water_level};
use crate::{
    ails::Cure,
    cans::CanKind,
    folk::{self, HAND, Piece},
    game::{Game, Home},
    house::{Site, Tap, cast},
    play::{Body, Deed, Pours, Tool},
    outfit::Outfit,
    plants::Pile,
    shape::{Look, mix, smooth},
    young::Gear,
};
use bevy::{light::NotShadowCaster, platform::collections::HashMap, prelude::*};
use std::f32::consts::{PI, TAU};

/// Which way somebody on the chair before a computer looks.
const AT_SCREEN: f32 = PI;
/// Metres from the shoulder to the hand.
const ARM: f32 = 0.56;

/// Somebody else in the house, as they are drawn: a little behind what is heard of them, so that
/// they walk and do not hop.
pub struct Figure {
    root: Entity,
    stream: Entity,
    /// What they were dressed in when they were built.
    wears: Outfit,
    pub feet: Vec3,
    yaw: f32,
    pitch: f32,
    low: f32,
    /// How fast they go, and how far along in their stride.
    pace: f32,
    stride: f32,
    /// How far they sit, type at the computer, their tool is tipped, and their can stands in a sink: 0 to 1.
    seated: f32,
    types: f32,
    tipped: f32,
    sunk: f32,
    /// How full their can is.
    can: f32,
    /// And how large it is.
    size: f32,
    /// Where they pour, or do something, and the tap that they fill the can at.
    onto: Vec3,
    tap: Option<Tap>,
    /// Whether they fill it with the hose that is on that tap.
    hosed: bool,
    /// The deed that was seen last, and for how many seconds it has gone on.
    deeds: u8,
    pub since: f32,
    /// Where water leaves the can, or soil the trowel.
    pub spout: Vec3,
    /// Where the hose is fixed to what they hold.
    pub hose: Vec3,
}

impl Figure {
    fn ahead(&self) -> Vec3 {
        Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos())
    }

    /// Where they hold what they carry.
    pub fn before(&self) -> Vec3 {
        self.feet + self.ahead() * 0.42 + Vec3::Y * (0.92 - 0.4 * self.low)
    }

    /// How full the can in their hand is, and how large.
    pub fn can_in_hand(&self) -> (f32, f32) {
        (self.can, self.size)
    }

    /// Lets one frame go by for everything that eases.
    fn ease(&mut self, b: &Body, home: &Home, dt: f32) {
        let part = |fast: f32| 1.0 - (-fast * dt).exp();
        let soon = part(11.0);
        // Out of reach of a walk, they are simply there.
        const LEAP: f32 = 2.5;
        let (to, yaw) = if b.typing { (Site::at(b.feet).chair(), AT_SCREEN) } else { (b.feet, b.yaw) };
        // Their arms and what they hold reach farther than they may walk: before a wall they stand back a little.
        const REACHES: f32 = 0.72;
        const BREAST: f32 = 1.1;
        const BACK: f32 = 0.36;
        let ahead = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let wall = if b.typing || b.sits { None } else { cast(&home.house.solids, to + Vec3::Y * BREAST, ahead, REACHES) };
        let to = to - ahead * wall.map_or(0.0, |w| (REACHES - w.at.with_y(0.0).distance(to.with_y(0.0))).clamp(0.0, BACK));
        let was = self.feet;
        self.feet = if was.distance(to) > LEAP { to } else { was + (to - was) * soon };
        // The short way round.
        self.yaw += ((yaw - self.yaw + PI).rem_euclid(TAU) - PI) * soon;
        // (Who sits by the fire has their hands in their lap.)
        self.types += (b.typing as u8 as f32 - self.types) * part(7.0);
        self.pitch += (if b.typing { -0.15 } else { b.pitch } - self.pitch) * soon;
        self.seated += ((b.typing || b.sits) as u8 as f32 - self.seated) * part(7.0);
        let pace = if dt > 0.0 { (was.with_y(0.0).distance(self.feet.with_y(0.0)) / dt).min(4.0) } else { 0.0 };
        self.pace += (pace - self.pace) * soon;
        self.stride += self.pace * dt * 5.2;
        self.since += dt;
        if self.deeds != b.deeds {
            (self.deeds, self.since) = (b.deeds, 0.0);
        }
        if b.pours != Pours::Nothing || self.since == 0.0 {
            self.onto = b.onto;
        }
        if b.pours == Pours::Tap {
            self.tap = home.house.taps.iter().min_by(|x, y| x.stand.distance(b.onto).total_cmp(&y.stand.distance(b.onto))).copied();
        }
        self.tipped += (matches!(b.pours, Pours::Water | Pours::Soil) as u8 as f32 - self.tipped) * part(10.0);
        self.sunk += ((b.pours == Pours::Tap) as u8 as f32 - self.sunk) * part(7.0);
        // (What is heard of the can comes in steps.)
        self.can += (b.can - self.can) * part(8.0);
        // Down to what stands on the floor.
        let busy = self.tipped.max(self.reach(b));
        // (With a hose nobody has to bend down.)
        let busy = if has_hose(b) { 0.0 } else { busy };
        let down = busy * (1.0 - self.onto.y / 0.7).clamp(0.0, 1.0) * 0.85;
        self.low += ((b.crouched as u8 as f32).max(down) - self.low) * part(9.0);
    }

    /// How far a hand is out for something that is done in a moment.
    fn reach(&self, b: &Body) -> f32 {
        match b.deed {
            Deed::Nothing => 0.0,
            Deed::Spray => Deed::aims(self.since),
            Deed::Rake => Deed::strokes(self.since),
            _ => Deed::reach(self.since),
        }
    }

    /// How far down the hips and what is over them are.
    fn lowered(&self) -> f32 {
        mix(0.42 * self.low, 0.40, self.seated)
    }

    /// How far an arm is lifted so that the hand gets to a height over the floor.
    fn lifted_to(&self, height: f32) -> f32 {
        ((Piece::ArmRight.at().y - self.lowered() - height) / ARM).clamp(-0.6, 0.93).acos()
    }

    /// Both arms, in radians forward.
    fn arms(&self, b: &Body, carries: bool, t: f32) -> [f32; 2] {
        let step = (self.pace / 2.0).min(1.0);
        let swing = self.stride.sin() * 0.45 * step;
        // At the keys, one hand after the other.
        let keys = |shift: f32| 1.02 + (t * 13.0 + shift).sin().max(0.0) * 0.05;
        let (mut left, mut right) = (-swing, if b.tool == Tool::Hands { swing } else { 0.55 + swing * 0.27 });
        // Over the pot, high enough for what the tool holds.
        let over = if b.tool == Tool::Water { 0.52 } else { 0.42 };
        let up = if has_hose(b) { self.lifted_to(1.0 - 0.42 * self.low) } else { self.lifted_to(self.onto.y + over) };
        right = mix(right, up, self.tipped);
        right = mix(right, self.lifted_to(self.onto.y + 0.25), self.sunk);
        if self.hosed {
            // The other hand has the nozzle.
            const NOZZLE_OVER: f32 = 0.72;
            left = mix(left, self.lifted_to(self.onto.y + NOZZLE_OVER), self.sunk);
        }
        let deed = self.reach(b);
        let to = self.lifted_to(self.onto.y + match b.deed { Deed::Lamp => -0.2, Deed::Spray => 0.38, _ => 0.2 });
        right = mix(right, to, deed);
        if matches!(b.deed, Deed::Set | Deed::Lift | Deed::Open | Deed::Harvest | Deed::Clear) {
            left = mix(left, to, deed);
        }
        if carries {
            (left, right) = (1.0, 1.0);
        }
        /// Forward and down, onto the knees.
        const LAP: f32 = 0.62;
        let rests = (self.seated - self.types).clamp(0.0, 1.0);
        if b.tool == Tool::Hands && !carries {
            (left, right) = (mix(left, LAP, rests), mix(right, LAP, rests));
        }
        [mix(left, keys(0.0), self.types), mix(right, keys(2.4), self.types)]
    }

    /// How a tool is held by a hand whose arm is lifted so far: as upright as its holder would.
    fn held(&self, tool: Tool, kind: usize, arm: f32, shake: f32) -> Transform {
        // Where the fingers close about it.
        let (grasp, lean) = match tool {
            Tool::Water => (Vec3::new(0.0, 0.2, 0.005), -0.72 * self.tipped),
            Tool::Soil => (Vec3::new(0.0, 0.06, 0.0), -0.95 - 0.35 * self.tipped + shake * self.tipped),
            Tool::Food | Tool::Care => (Vec3::new(0.0, 0.09, 0.0), 0.0),
            // (Their points away from whoever holds them, and a little towards the ground.)
            Tool::Gear if Gear::ALL.get(kind).is_some_and(|g| g.digs()) => (Vec3::new(0.0, 0.06, 0.0), Gear::POINTS),
            _ => (Vec3::new(0.0, -0.05, 0.0), -0.3),
        };
        let turn = Quat::from_rotation_x(lean - arm);
        Transform::from_translation(HAND - turn * grasp).with_rotation(turn)
    }
}

/// By their seats.
#[derive(Resource, Default)]
pub struct Folk(pub HashMap<u8, Figure>);

#[derive(Component)]
pub struct PieceOf(u8, Piece);

/// A tool in somebody's hand; of seeds, the packet of a kind.
#[derive(Component)]
pub struct TheirTool(u8, Tool, usize);

/// The water that stands in somebody's can, and what runs into it from a tap.
#[derive(Component)]
pub struct TheirLevel(u8);
#[derive(Component)]
pub struct TheirStream(u8);

/// Everything about the others that moves.
type Moves<'w, 's> = (
    Query<'w, 's, (&'static PieceOf, &'static mut Transform)>,
    Query<'w, 's, (&'static TheirTool, &'static mut Transform, &'static mut Visibility)>,
    Query<'w, 's, (&'static TheirLevel, &'static mut Transform)>,
    Query<'w, 's, (&'static TheirStream, &'static mut Transform, &'static mut Visibility)>,
    Query<'w, 's, &'static mut Transform>,
);

/// Hangs a piece of somebody, or what they hold, on what moves it.
pub fn wear(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, pile: Pile, on: Entity, shades: bool) {
    /// Clothes and skin take the light as walls do, a little under the open sky's.
    const LIGHT: f32 = 0.72;
    for (look, mut shape) in pile {
        shape.lit(|_, _| Vec3::splat(LIGHT));
        let mut part = commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.looks[&look].clone()), Transform::default(), ChildOf(on)));
        if !shades {
            part.insert(NotShadowCaster);
        }
    }
}

/// Somebody new, with everything they may ever hold.
fn enters(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, seat: u8, b: &Body) -> Figure {
    let root = commands.spawn((Transform::from_translation(b.feet), Visibility::Inherited)).id();
    let wears = |commands: &mut Commands, meshes: &mut Assets<Mesh>, pile: Pile, on: Entity| wear(commands, meshes, kit, pile, on, true);
    let mut hand = root;
    for which in Piece::ALL {
        let part = commands.spawn((PieceOf(seat, which), Transform::from_translation(which.at()), Visibility::Inherited, ChildOf(root))).id();
        wears(commands, meshes, folk::piece(which, &b.outfit), part);
        if which == Piece::ArmRight {
            hand = part;
        }
    }
    for (InHand(tool, kind), pile) in tools() {
        let held = commands.spawn((TheirTool(seat, tool, kind), Transform::default(), Visibility::Hidden, ChildOf(hand))).id();
        if tool == Tool::Water && kind != super::HOSE_KIND {
            commands.spawn((TheirLevel(seat), Mesh3d(meshes.add(mesh(water_level()))), MeshMaterial3d(kit.looks[&Look::Glaze].clone()), Transform::default(), NotShadowCaster, ChildOf(held)));
        }
        wears(commands, meshes, pile, held);
        super::spray::trigger(commands, meshes, kit, &InHand(tool, kind), Some(seat), held);
        super::packets::stick(commands, kit, &InHand(tool, kind), held);
    }
    let stream = commands.spawn((TheirStream(seat), Mesh3d(meshes.add(mesh(super::running()))), MeshMaterial3d(kit.drop.clone()), Transform::default(), Visibility::Hidden, NotShadowCaster)).id();
    Figure {
        root, stream, wears: b.outfit, feet: b.feet, yaw: b.yaw, pitch: b.pitch, low: 0.0, pace: 0.0, stride: 0.0, seated: 0.0, types: 0.0, tipped: 0.0, sunk: 0.0, size: 1.0, can: b.can,
        // (What they did before they were seen is over.)
        onto: b.onto, tap: None, hosed: false, deeds: b.deeds, since: Deed::TAKES, spout: b.feet, hose: b.feet,
    }
}

/// The others, walking about and seeing to their plants.
pub fn people(mut commands: Commands, time: Res<Time>, home: Res<Home>, game: Res<Game>, kit: Res<Kit>, mut folk: ResMut<Folk>, mut meshes: ResMut<Assets<Mesh>>, mut all: ParamSet<Moves>) {
    let others = &game.play.others;
    folk.0.retain(|seat, f| {
        // (In other clothes they are built anew.)
        let there = others.iter().any(|o| o.seat == *seat && o.body.outfit == f.wears);
        if !there {
            commands.entity(f.root).despawn();
            commands.entity(f.stream).despawn();
        }
        there
    });
    let (dt, t) = (time.delta_secs(), time.elapsed_secs());
    for o in others {
        let f = folk.0.entry(o.seat).or_insert_with(|| enters(&mut commands, &mut meshes, &kit, o.seat, &o.body));
        f.ease(&o.body, &home, dt);
        f.hosed = f.tap.is_some_and(|tap| super::spigot::is_hosed(&tap, &game));
        // (Whoever is in the other house is not seen from here.)
        if let Ok(mut root) = commands.get_entity(f.root) {
            root.insert(super::visible(Site::at(o.body.feet) == game.play.site()));
        }
        if let Ok(mut at) = all.p4().get_mut(f.root) {
            *at = Transform::from_translation(f.feet).with_rotation(Quat::from_rotation_y(f.yaw));
        }
    }
    for (PieceOf(seat, which), mut at) in &mut all.p0() {
        let (Some(f), Some(o)) = (folk.0.get(seat), others.iter().find(|o| o.seat == *seat)) else { continue };
        *at = posed(*which, f, &o.body, o.holds.is_some(), t);
    }
    let shake = (t * 9.0).sin() * 0.08;
    for (TheirTool(seat, tool, kind), mut at, mut shown) in &mut all.p1() {
        let (Some(f), Some(o)) = (folk.0.get_mut(seat), others.iter().find(|o| o.seat == *seat)) else { continue };
        let b = &o.body;
        let yes = b.tool == *tool && o.holds.is_none() && !b.typing && (!matches!(tool, Tool::Seeds | Tool::Water | Tool::Soil | Tool::Food | Tool::Care | Tool::Gear) || *kind == b.kind as usize);
        shown.set_if_neq(super::visible(yes));
        if !yes {
            continue;
        }
        let arm = posed(Piece::ArmRight, f, b, false, t);
        let own = Transform::from_translation(f.feet).with_rotation(Quat::from_rotation_y(f.yaw)) * arm;
        *at = f.held(*tool, *kind, f.arms(b, false, t)[1], shake);
        if *tool == Tool::Water && *kind == super::HOSE_KIND {
            // Level, or a little down at what is watered.
            let turn = Quat::from_rotation_x(mix(-0.35, -0.12, f.tipped) - f.arms(b, false, t)[1]);
            *at = Transform::from_translation(HAND - turn * Vec3::new(0.0, 0.09, 0.05)).with_rotation(turn);
            let hand = own * *at;
            (f.spout, f.hose) = (hand.transform_point(super::water::NOZZLE), hand.transform_point(crate::cans::HOSE_ENDS));
            continue;
        }
        let sprays = *tool == Tool::Care && Cure::ALL.get(*kind).is_some_and(|c| c.sprays());
        if sprays {
            at.rotation *= Quat::from_rotation_y(PI);
        } else if matches!(tool, Tool::Food | Tool::Care) {
            at.rotation *= Quat::from_rotation_x(super::SHAKES_OUT * f.reach(b));
        }
        if let (Tool::Water, Some(tap)) = (tool, f.tap) {
            super::under(&mut at, &own, &tap, smooth(f.sunk));
        }
        if *tool == Tool::Water {
            f.size = CanKind::ALL.get(*kind).map_or(1.0, |k| k.def().size);
            at.scale = Vec3::splat(f.size);
        }
        // The rose of the can, the nozzle of a bottle, or the tip of the trowel.
        f.spout = (own * *at).transform_point(match tool {
            Tool::Water => Vec3::new(0.0, 0.155, -0.225),
            _ if sprays => Cure::NOZZLE,
            _ => Vec3::new(0.0, 0.26, 0.012),
        });
    }
    for (TheirLevel(seat), mut at) in &mut all.p2() {
        if let Some(f) = folk.0.get(seat) {
            at.translation.y = super::stands(f.can);
        }
    }
    for (TheirStream(seat), mut at, mut shown) in &mut all.p3() {
        let runs = folk.0.get(seat).and_then(|f| {
            let filling = others.iter().any(|o| o.seat == *seat && o.body.pours == Pours::Tap);
            let tap = f.tap?;
            super::spigot::dry(&tap, &game, super::stream(&tap, smooth(f.sunk), filling, (f.can, f.size), t))
        });
        shown.set_if_neq(super::visible(runs.is_some()));
        if let Some(to) = runs {
            *at = to;
        }
    }
}

/// How a piece of somebody stands.
fn posed(which: Piece, f: &Figure, b: &Body, carries: bool, t: f32) -> Transform {
    // Down on the haunches: hips lower, knees out before, the back bent.
    let (swing, step) = (f.stride.sin(), (f.pace / 2.0).min(1.0));
    let [left, right] = f.arms(b, carries, t);
    let leg = |swing: f32| mix(swing * 0.55 * step, 1.3, f.seated);
    let turn = match which {
        Piece::LegLeft => leg(swing),
        Piece::LegRight => leg(-swing),
        Piece::ArmLeft => left,
        Piece::ArmRight => right,
        Piece::Trunk => -0.03 * step,
        Piece::Head => f.pitch * 0.6,
    };
    let legs = matches!(which, Piece::LegLeft | Piece::LegRight);
    let mut place = which.at();
    place.y -= if legs { mix(0.38 * f.low, 0.36, f.seated) } else { f.lowered() };
    let size = if legs { Vec3::new(1.0, mix(1.0 - 0.43 * f.low, 0.62, f.seated), 1.0) } else { Vec3::ONE };
    Transform::from_translation(place).with_rotation(Quat::from_rotation_x(turn)).with_scale(size)
}
