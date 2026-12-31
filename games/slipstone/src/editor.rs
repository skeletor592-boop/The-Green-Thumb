//! The level editor. A piece in hand follows the cursor; its knobs are on the left, the shelves
//! along the bottom, and everything is a button on a pad, a key, or the mouse.

use crate::{
    controls::{Do, Hold, Inputs, Menu},
    face::Faces,
    geometry::{self, spin},
    level::{Kind, Laws, Level, MAX_PIECES, Piece, Skin, TINTS, Unit},
    look::look,
    menus::{Page, Pages},
    physics::{DT, Power, World as CourseWorld, clock},
    race::{Launch, Phase, Racer, Rig, Run, Scene, Source},
    save::{self, Profile, Settings},
    sound::{Fx, Speaker},
    stage::{Builder, Kit, Stage, model},
    together::{Change, Hand},
    ui::{self, DIM, INK, cap, paint, text},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::PrimitiveTopology,
    prelude::*,
    window::PrimaryWindow,
};
use oz_input::nav::{Direction, Repeater};
use std::f32::consts::{FRAC_PI_2, PI};

/// What the menus can tell the editor to do.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Order {
    Test,
    TestHere,
    Undo,
    Redo,
    SelectArea,
    Mirror,
    Stamp(usize),
    Copy,
    Save,
    Exit,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Area {
    No,
    /// Waiting for a first corner, then a second.
    First,
    Second(IVec3),
}

#[derive(Clone, PartialEq)]
struct Snap {
    pieces: Vec<Piece>,
    laws: Laws,
    world: u8,
}

#[derive(Resource)]
pub struct Editor {
    pub level: Level,
    pub file: String,
    cursor: IVec3,
    /// What is about to be placed, relative to the cursor. More than one: a stamp or a copy.
    hand: Vec<Piece>,
    /// Taken off the course to be moved: put back if dropped.
    lifted: Vec<Piece>,
    shelf: usize,
    slot: usize,
    knob: usize,
    grid: usize,
    chain: bool,
    /// At the end of the last piece placed, until the cursor is moved away.
    joined: bool,
    area: Area,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    yaw: f32,
    pitch: f32,
    distance: f32,
    focus: Vec3,
    pub orders: Vec<Order>,
    /// Show the level again.
    stale: bool,
    unsaved: f32,
    tested_from_start: bool,
    note: (String, f32),
    walk: Repeater,
    turn: Repeater,
    held: f32,
    pub tool: Tool,
    /// The placed piece whose knobs are on show.
    chosen: Option<usize>,
    /// What the mouse points at, for choosing.
    pointed: Option<usize>,
    /// Seconds since a placed piece was last turned at its knobs: one undo takes back the lot.
    tuned: f32,
    /// How far the scene list is scrolled.
    scroll: usize,
    pub lines: bool,
    /// The pad's shelf button is down: the other buttons mean something else.
    more: bool,
    /// ...and one of them was used, so letting go does not change the shelf.
    used_more: bool,
    /// Things just done for the first steps (see [`STEPS`]).
    did: Vec<&'static str>,
    looked: f32,
    /// The view goes after the cursor: when keys or a stick move it, never for the mouse.
    follow: bool,
    /// The mouse is what points, until keys or a stick move the cursor.
    live: bool,
    /// Where the mouse was when a piece joined on: it stays joined until the mouse has gone from there.
    anchor: Option<IVec3>,
    drag: Drag,
    /// Pixels the mouse went since its button went down.
    dragged: f32,
    fly_speed: f32,
    /// Flying without holding the button.
    free: bool,
    pub grip: Grip,
    /// Turn and height of the hand before it clicked on to an end.
    loose: Option<(i32, u8)>,
    /// What was copied last.
    copied: Option<Piece>,
    /// The grid before snapping was turned off.
    coarse: usize,
    /// Where the view is on its way to, and how far off.
    goal: Option<(Vec3, f32)>,
    /// The row clicked last, and how long ago.
    clicked: (usize, f32),
    /// The room each piece takes, kept as they are costly to work out.
    shapes: Vec<Form>,
}

/// What the mouse is doing with a button held down.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Drag {
    #[default]
    No,
    /// Looking about from where the eye is, and flying.
    Fly,
    /// Round the middle of the view.
    Orbit(MouseButton),
    Pan,
    Zoom,
    /// A chosen piece over the floor: where it was taken hold of, and where the piece was. The last
    /// is for a click on a piece that was chosen already, which goes on to the one behind it.
    Slide(Vec3, IVec3, bool),
    /// A chosen piece along one arrow, from how far along it.
    Arrow(usize, f32, IVec3),
    /// A chosen piece round, a quarter at a time: pixels gone, and the turn it had.
    Turn(f32, u8),
    /// A chosen piece larger or smaller along one arrow: which, from how far along, which number
    /// that is and what it was.
    Size(usize, f32, usize, i16),
    /// A knob, turned by going left and right.
    Knob(f32),
}

/// What the handles on a chosen piece do.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Grip {
    #[default]
    Move,
    Turn,
    Size,
}

/// Which of a piece's numbers makes it larger along a direction of the world.
fn sized(p: &Piece, axis: usize) -> Option<usize> {
    let own = if p.rot % 2 == 1 { [2, 1, 0][axis] } else { axis };
    let names: &[&str] = [&["WIDTH", "RADIUS"][..], &["HEIGHT", "RISE", "DEPTH"], &["LENGTH", "RADIUS"]][own];
    names.iter().find_map(|n| p.kind.params().iter().position(|q| q.name == *n))
}

/// A placed piece as the mouse feels it.
struct Form {
    of: Piece,
    mid: Vec3,
    half: Vec3,
    faces: Vec<[Vec3; 3]>,
    /// Where the next piece joins on and which way it goes, and where this one began.
    end: Option<(IVec3, u8)>,
    start: IVec3,
}

impl Form {
    fn new(p: &Piece) -> Self {
        let (mid, half) = geometry::bounds(p);
        let faces = geometry::build(p).iter().flat_map(|f| f.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| f.positions[i as usize])).collect::<Vec<_>>()).collect();
        Self { of: *p, mid, half: half.max(Vec3::splat(0.25)), faces, end: joint(p), start: p.at + spin(IVec3::new(0, 0, reach(p)), p.rot) }
    }

    /// How far along a ray it is, if it is met at all.
    fn hit(&self, from: Vec3, along: Vec3) -> Option<f32> {
        let (a, b) = ((self.mid - self.half - from) / along, (self.mid + self.half - from) / along);
        let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
        if !(near <= far && far > 0.0) {
            return None;
        }
        if self.faces.is_empty() {
            // Small things in big ones (gems in a gravity field) are what is meant.
            return Some(near.max(0.0) + (self.half.x * self.half.y * self.half.z).sqrt() * 0.4);
        }
        self.faces
            .iter()
            .filter_map(|[a, b, c]| {
                let (u, v) = (b - a, c - a);
                let n = along.cross(v);
                let det = u.dot(n);
                if det.abs() < 1e-7 {
                    return None;
                }
                let s = from - a;
                let x = s.dot(n) / det;
                let q = s.cross(u);
                let y = along.dot(q) / det;
                let t = v.dot(q) / det;
                (x >= 0.0 && y >= 0.0 && x + y <= 1.0 && t > 0.0).then_some(t)
            })
            .min_by(f32::total_cmp)
    }
}

/// How far along a line the place nearest to a ray is.
fn along_line(line: Vec3, way: Vec3, from: Vec3, along: Vec3) -> Option<f32> {
    let k = way.dot(along);
    let d = 1.0 - k * k;
    let w = line - from;
    (d > 1e-3).then(|| (k * along.dot(w) - way.dot(w)) / d)
}

/// How long the arrows on a chosen piece are: the same on the screen from near and far.
fn arrow(distance: f32) -> f32 {
    distance.max(3.0) * 0.15
}

/// From the middle of the view to the eye. The panels leave a window that is not in the middle of
/// the screen, so the eye is off to one side.
fn eye(turn: Quat, distance: f32) -> Vec3 {
    let px = distance * 0.00134;
    turn * (Vec3::Z * distance + Vec3::new(52.0 * px, -52.0 * px, 0.0))
}

/// The first steps, one at a time: kept as done under these names. Keys, sticks, what, why.
pub const STEPS: [(&str, &str, &str); 11] = [
    ("ed-move", "MOVE THE PART IN HAND", "IT CLICKS ON TO THE END OF ANOTHER WHEN IT COMES NEAR"),
    ("ed-look", "LOOK AROUND", "WITH THE MOUSE: HOLD RIGHT AND FLY WITH W A S D, HOLD MIDDLE TO MOVE THE VIEW"),
    ("ed-part", "PICK ANOTHER PART", "THE SHELF ALONG THE BOTTOM HOLDS THEM"),
    ("ed-place", "PLACE IT", "AS OFTEN AS YOU LIKE. A RIGHT CLICK PUTS IT AWAY"),
    ("ed-turn", "TURN IT", "A QUARTER TURN EACH PRESS"),
    ("ed-high", "GO HIGHER OR LOWER", "THE GRID AND THE CURSOR MOVE WITH IT"),
    ("ed-knob", "TURN A KNOB", "UP AND DOWN PICK A KNOB, LEFT AND RIGHT TURN IT. EVERY PART HAS ITS OWN"),
    ("ed-shelf", "OPEN ANOTHER SHELF", "CURVES, RIDES, TROUBLE, BOUNCE, PUZZLES AND MORE"),
    ("ed-choose", "CHOOSE A PLACED PART", "THEN W MOVES IT BY ITS ARROWS, E TURNS IT, R SIZES IT. OR USE ITS KNOBS"),
    ("ed-undo", "UNDO", "NOTHING YOU TRY IS EVER LOST"),
    ("ed-test", "PLAY YOUR LEVEL", "FINISH IT ONCE AND IT IS READY TO SHARE. PAUSE BRINGS YOU BACK"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tool {
    /// Put the piece in hand down.
    #[default]
    Build,
    /// Pick placed pieces and change them where they are.
    Select,
}

const GRIDS: [i32; 4] = [1, 2, 4, 8];

impl Default for Editor {
    fn default() -> Self {
        Self {
            level: Level::default(),
            file: String::new(),
            cursor: IVec3::ZERO,
            hand: vec![Piece::new(Kind::Box, IVec3::ZERO)],
            lifted: Vec::new(),
            shelf: 0,
            slot: 0,
            knob: 0,
            grid: 1,
            chain: true,
            joined: false,
            area: Area::No,
            undo: Vec::new(),
            redo: Vec::new(),
            yaw: 0.6,
            pitch: 0.7,
            distance: 22.0,
            focus: Vec3::ZERO,
            orders: Vec::new(),
            stale: true,
            unsaved: 0.0,
            tested_from_start: false,
            note: (String::new(), 0.0),
            walk: Repeater::default(),
            turn: Repeater::default(),
            held: 0.0,
            tool: Tool::Build,
            chosen: None,
            pointed: None,
            tuned: 9.0,
            scroll: 0,
            lines: true,
            more: false,
            used_more: false,
            did: Vec::new(),
            looked: 0.0,
            follow: true,
            live: false,
            anchor: None,
            drag: Drag::No,
            dragged: 0.0,
            fly_speed: 14.0,
            free: false,
            grip: Grip::Move,
            loose: None,
            copied: None,
            coarse: 1,
            goal: None,
            clicked: (usize::MAX, 9.0),
            shapes: Vec::new(),
        }
    }
}

/// Which knob is where: a piece's own, then the ones every piece has.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Knob {
    Own(usize),
    Surface,
    Paint,
    Turn,
    Grid,
    Chain,
}

struct Dial {
    knob: Knob,
    name: &'static str,
    value: String,
    /// 0..1 round the dial.
    k: f32,
}

/// How long a piece is ahead of its middle, for pieces placed by their middle.
fn reach(piece: &Piece) -> i32 {
    match piece.kind {
        Kind::Box => piece.p[2] as i32 / 2,
        Kind::Mover | Kind::Pillar | Kind::Crumble | Kind::Blinker | Kind::Belt | Kind::Lift | Kind::Flipper | Kind::Swing | Kind::Trampoline => piece.p[1] as i32 / 2,
        Kind::Disc | Kind::Turntable | Kind::Bowl | Kind::Dome | Kind::Funnel => piece.p[0] as i32,
        _ => 0,
    }
}

/// Where the next piece joins on, and which way it goes on.
fn joint(p: &Piece) -> Option<(IVec3, u8)> {
    match p.kind {
        Kind::Disc | Kind::Turntable | Kind::Bowl | Kind::Dome | Kind::Funnel => Some((p.at + spin(IVec3::new(0, 0, -reach(p)), p.rot), geometry::exit(p).1)),
        k if k.solid() || k == Kind::Drum || reach(p) > 0 => Some(geometry::exit(p)),
        _ => None,
    }
}

/// Left becomes right.
pub fn mirrored(mut p: Piece) -> Piece {
    p.at.x = -p.at.x;
    p.rot = (4 - p.rot) % 4;
    match p.kind {
        Kind::Bend | Kind::Spiral => p.p[4] = 1 - p.p[4],
        Kind::PipeBend => p.p[3] = 1 - p.p[3],
        Kind::Loop | Kind::Rails => p.p[2] = -p.p[2],
        Kind::Corkscrew => p.p[3] = 1 - p.p[3],
        Kind::Drum | Kind::Sieve => p.p[6] = 1 - p.p[6],
        Kind::Carousel => p.p[5] = 1 - p.p[5],
        Kind::Roller if p.p[3] == 0 => p.p[2] = -p.p[2],
        Kind::Mover | Kind::Warp => p.p[if p.kind == Kind::Mover { 2 } else { 0 }] *= -1,
        Kind::Spinner | Kind::Turntable => p.p[3] = 1 - p.p[3],
        _ => {}
    }
    p
}

fn piece(kind: Kind, at: [i32; 3], rot: u8, skin: Skin, p: &[i16]) -> Piece {
    let mut out = Piece { rot, skin, ..Piece::new(kind, at.into()) };
    out.p[..p.len()].copy_from_slice(p);
    out
}

/// Ready-made stretches of track.
pub const STAMPS: [&str; 10] = ["BOOST LOOP", "TWIN MOVERS", "PINBALL FIELD", "CRUSHER ALLEY", "JUMP OVER", "S-BEND", "LASER HALL", "CROSSED BRIDGES", "CANNON SHOT", "GOAL PLAZA"];

pub fn stamp(index: usize) -> Vec<Piece> {
    use Skin::{Accent, Bouncy, Ice, Track, Wall};
    let bx = |at: [i32; 3], size: [i16; 3], skin| piece(Kind::Box, at, 0, skin, &size);
    match index {
        0 => vec![
            bx([0, 0, -12], [10, 1, 24], Track),
            piece(Kind::Boost, [0, 0, -14], 0, Accent, &[6, 6, 32]),
            piece(Kind::Loop, [0, 0, -24], 0, Accent, &[12, 10, 12]),
            bx([12, 0, -30], [10, 1, 12], Track),
        ],
        1 => vec![
            piece(Kind::Mover, [0, 0, -6], 0, Accent, &[10, 10, 0, 0, 14, 50, 0]),
            piece(Kind::Mover, [0, 0, -46], 0, Accent, &[10, 10, 0, 0, 14, 50, 25]),
            bx([0, 0, -72], [10, 1, 12], Track),
        ],
        2 => {
            let mut v = vec![bx([0, 0, -20], [28, 1, 40], Accent)];
            for (x, z, r) in [(0, -8, 2), (-8, -14, 2), (8, -14, 2), (0, -20, 3), (-8, -27, 2), (8, -27, 2), (0, -33, 2)] {
                v.push(piece(Kind::Bumper, [x, 0, z], 0, Track, &[r, 14]));
            }
            v.extend([-14, 14].map(|x| bx([x, 3, -20], [1, 3, 40], Bouncy)));
            v
        }
        3 => {
            let mut v = vec![bx([0, 0, -24], [10, 1, 48], Track)];
            v.extend((0..3).map(|i| piece(Kind::Crusher, [0, 0, -10 - i * 14], 0, Accent, &[10, 4, 6, 8, 30, i as i16 * 8])));
            v
        }
        4 => vec![
            bx([0, 0, -8], [10, 1, 16], Track),
            piece(Kind::Ramp, [0, 0, -16], 0, Accent, &[10, 6, 14]),
            piece(Kind::Ring, [0, 10, -46], 0, Accent, &[7, 1]),
            bx([0, -4, -74], [12, 1, 32], Track),
        ],
        5 => vec![
            piece(Kind::Bend, [0, 0, 0], 0, Track, &[24, 10, 25, 0, 1]),
            piece(Kind::Bend, [24, 0, -24], 3, Track, &[24, 10, 25, 0, 0]),
        ],
        6 => {
            let mut v = vec![bx([0, 0, -26], [10, 1, 52], Track)];
            v.extend((0..4).map(|i| piece(Kind::Laser, [0, 0, -8 - i * 12], 0, Accent, &[10, 1, 12, 12, i as i16 * 6])));
            v
        }
        7 => vec![bx([0, 0, -30], [3, 1, 60], Ice), bx([0, 14, -30], [40, 1, 4], Accent), piece(Kind::Gem, [0, 0, -30], 0, Track, &[]), bx([0, 0, -66], [12, 1, 12], Track)],
        8 => vec![bx([0, 0, -6], [10, 1, 12], Track), piece(Kind::Cannon, [0, 0, -8], 0, Accent, &[28, 45]), bx([0, 0, -168], [20, 1, 24], Accent)],
        _ => {
            let mut v = vec![piece(Kind::Disc, [0, 0, -14], 0, Accent, &[14, 1]), piece(Kind::Goal, [0, 0, -18], 0, Track, &[10])];
            v.extend([-10, 10].map(|x| piece(Kind::Decor, [x, 0, -14], 0, Wall, &[1, 8, 0])));
            v
        }
    }
}

impl Editor {
    pub fn open(&mut self, file: String, level: Level) {
        *self = Self { file, chain: self.chain, lines: self.lines, ..default() };
        // Start where the course leaves off.
        let end = level.pieces.iter().rev().find(|p| p.kind.solid()).copied();
        (self.cursor, self.hand[0].rot) = end.map_or((IVec3::ZERO, 0), |p| geometry::exit(&p));
        self.joined = true;
        self.focus = self.cursor.as_vec3() * 0.5;
        self.level = level;
    }

    fn turned(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch)
    }

    /// The mouse turns or moves the view: it is held where it is and out of sight.
    pub fn looking(&self) -> bool {
        matches!(self.drag, Drag::Fly | Drag::Orbit(_) | Drag::Pan | Drag::Zoom) && self.dragged > 3.0
    }

    /// For scripts: where everything is.
    pub fn told(&self) -> String {
        format!("{:?} cursor {} focus {:.1} yaw {:.2} pitch {:.2} far {:.1} chosen {:?} at {:?} hand {:?} pieces {} undo {}", self.tool, self.cursor, self.focus, self.yaw, self.pitch, self.distance, self.chosen, self.chosen.map(|i| self.level.pieces[i].at.to_string()), self.hand[0].kind, self.level.pieces.len(), self.undo.len())
    }

    /// Works out anew what has changed since last time.
    fn measure(&mut self) {
        self.shapes.truncate(self.level.pieces.len());
        for (i, p) in self.level.pieces.iter().enumerate() {
            match self.shapes.get_mut(i) {
                Some(f) if f.of == *p => {}
                Some(f) => *f = Form::new(p),
                None => self.shapes.push(Form::new(p)),
            }
        }
    }

    /// Brings the chosen piece, or the cursor, to the middle of the view.
    fn look_at_it(&mut self) {
        self.goal = Some(match self.chosen.and_then(|i| self.shapes.get(i)) {
            Some(f) => (f.mid, (f.half.length() * 2.4 + 6.0).clamp(8.0, 120.0)),
            None => (self.cursor.as_vec3() * 0.5, 22.0),
        });
        self.follow = false;
    }

    fn snapshot(&self) -> Snap {
        Snap { pieces: self.level.pieces.clone(), laws: self.level.laws, world: self.level.world }
    }

    /// Call before changing the level.
    pub fn mark(&mut self) {
        let now = self.snapshot();
        if self.undo.last() != Some(&now) {
            self.undo.push(now);
            if self.undo.len() > 300 {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        // It is another course now, so its time has to be earned again.
        self.level.par = 0;
        self.stale = true;
        self.unsaved += 0.001;
    }

    fn step_back(&mut self, forward: bool) -> bool {
        let now = self.snapshot();
        let from = if forward { &mut self.redo } else { &mut self.undo };
        let Some(then) = from.pop() else { return false };
        if forward { self.undo.push(now) } else { self.redo.push(now) }
        (self.level.pieces, self.level.laws, self.level.world) = (then.pieces, then.laws, then.world);
        self.level.par = 0;
        self.stale = true;
        self.unsaved += 0.001;
        self.chosen = self.chosen.filter(|i| *i < self.level.pieces.len());
        true
    }

    pub fn back(&mut self) -> bool {
        self.step_back(false)
    }

    /// The level with what others did to it. It stays theirs when we undo our own.
    pub fn merge(&mut self, level: Level, foreign: &[Change]) {
        let chosen = self.chosen.and_then(|i| self.level.pieces.get(i)).map(|p| foreign.iter().fold(*p, |p, c| c.follow(p)));
        self.chosen = chosen.and_then(|p| level.pieces.iter().position(|q| *q == p));
        self.pointed = None;
        if chosen.is_some() && self.chosen.is_none() {
            // (Somebody took it away while we had hold of it.)
            self.drag = Drag::No;
        }
        for snap in self.undo.iter_mut().chain(&mut self.redo) {
            for c in foreign {
                match c {
                    Change::World(w) => snap.world = *w % 5,
                    Change::Laws(laws) => laws.iter().enumerate().for_each(|(i, v)| snap.laws.set(i, *v)),
                    _ => c.pieces(&mut snap.pieces),
                }
            }
        }
        self.level = level;
        self.level.par = 0;
        self.measure();
        self.stale = true;
        self.unsaved += 0.001;
    }

    /// Where we are and what we hold, for others to see.
    pub fn pointing(&self) -> Hand {
        let chosen = self.chosen.and_then(|i| self.level.pieces.get(i));
        match chosen {
            Some(p) => Hand { at: p.pos().into(), holds: Some((*p).into()) },
            None if self.tool == Tool::Build => {
                let p = self.placed()[0];
                Hand { at: p.pos().into(), holds: Some(p.into()) }
            }
            None => Hand { at: (self.cursor.as_vec3() * 0.5).into(), holds: None },
        }
    }

    pub fn save(&mut self) -> bool {
        self.unsaved = 0.0;
        save::save_level(&self.file, &self.level)
    }

    pub fn shelf(&self) -> usize {
        self.shelf
    }

    pub fn say(&mut self, text: impl Into<String>) {
        self.note = (text.into(), 2.6);
    }

    fn take(&mut self, shelf: usize, slot: usize) {
        self.shelf = shelf % Kind::SHELVES.len();
        let kinds = Kind::SHELVES[self.shelf].1;
        self.slot = slot % kinds.len();
        let old = self.hand[0];
        // Turn and paint carry over from the last piece.
        self.hand = vec![Piece { rot: old.rot, tint: old.tint, skin: old.skin, ..Piece::new(kinds[self.slot], IVec3::ZERO) }];
        self.knob = 0;
        self.lifted.clear();
        self.area = Area::No;
        self.tool = Tool::Build;
        self.chosen = None;
    }

    /// Where the hand's pieces would go.
    fn placed(&self) -> Vec<Piece> {
        let mut base = self.cursor;
        if self.joined && let [one] = self.hand.as_slice() {
            base += spin(IVec3::new(0, 0, -reach(one)), one.rot);
        }
        self.hand.iter().map(|p| Piece { at: base + p.at, ..*p }).collect()
    }

    /// Whose knobs these are.
    fn subject(&self) -> &Piece {
        self.chosen.and_then(|i| self.level.pieces.get(i)).unwrap_or(&self.hand[0])
    }

    /// Changes the piece on show: the one in hand, or a placed one where it stands.
    fn adjust(&mut self, change: impl FnOnce(&mut Piece)) {
        let Some(i) = self.chosen.filter(|i| *i < self.level.pieces.len()) else {
            change(&mut self.hand[0]);
            return;
        };
        if self.tuned > 1.0 {
            self.mark();
        }
        self.tuned = 0.0;
        change(&mut self.level.pieces[i]);
        self.level.par = 0;
        self.stale = true;
        self.unsaved += 0.001;
    }

    fn choose(&mut self, i: Option<usize>, go: bool) {
        self.chosen = i.filter(|i| *i < self.level.pieces.len());
        self.knob = 0;
        self.tuned = 9.0;
        if let Some(i) = self.chosen {
            self.tool = Tool::Select;
            self.cursor = self.level.pieces[i].at;
            self.joined = false;
            if go {
                self.follow = true;
                self.goal = None;
            }
            if i < self.scroll || i >= self.scroll + ROWS {
                self.scroll = i.saturating_sub(ROWS / 2);
            }
        }
    }

    /// The pieces a ray from the eye meets, nearest first.
    fn aimed(&self, from: Vec3, along: Vec3) -> Vec<(usize, f32)> {
        let mut met: Vec<_> = self.shapes.iter().enumerate().filter_map(|(i, f)| f.hit(from, along).map(|t| (i, t))).collect();
        met.sort_by(|a, b| a.1.total_cmp(&b.1));
        met
    }

    fn turn_hand(&mut self) {
        for p in &mut self.hand {
            p.at = spin(p.at, 1);
            p.rot = (p.rot + 1) % 4;
        }
    }

    fn dials(&self) -> Vec<Dial> {
        let mut out = Vec::new();
        let p = self.subject();
        if self.hand.len() == 1 || self.chosen.is_some() {
            for (i, param) in p.kind.params().iter().enumerate() {
                let v = p.p[i];
                let value = match (param.name, param.unit) {
                    ("LEFT / RIGHT", _) => ["LEFT", "RIGHT"][v.clamp(0, 1) as usize].into(),
                    ("UP / ALONG", _) => ["UP", "ALONG"][v.clamp(0, 1) as usize].into(),
                    ("BACKWARDS", _) => ["NO", "YES"][v.clamp(0, 1) as usize].into(),
                    ("STYLE", _) => crate::scenery::STYLES.get(v as usize).copied().unwrap_or("?").into(),
                    ("POWER", _) if p.kind == Kind::Power => Power::from(v).title().into(),
                    ("AHEAD / SIDE", _) => ["AHEAD", "SIDE"][v.clamp(0, 1) as usize].into(),
                    ("WALL / FLOOR", _) => ["WALL", "FLOOR"][v.clamp(0, 1) as usize].into(),
                    ("STARTED BY", _) if v == 0 => "RIDING".into(),
                    ("STARTED BY" | "CHANNEL" | "KEY COLOR", _) => ["ALL GEMS", "RED", "SKY", "YELLOW", "PURPLE", "GREEN", "PINK", "ORANGE", "TEAL", "BLUE"][v.clamp(0, 9) as usize].into(),
                    (_, Unit::Half) => format!("{:.1} M", v as f32 * 0.5),
                    (_, Unit::Tenth) => format!("{:.1} S", v as f32 * 0.1),
                    _ => v.to_string(),
                };
                out.push(Dial { knob: Knob::Own(i), name: param.name, value, k: (v - param.min) as f32 / (param.max - param.min).max(1) as f32 });
            }
            if p.kind.skinned() {
                let at = Skin::ALL.iter().position(|s| *s == p.skin).unwrap_or(0);
                out.push(Dial { knob: Knob::Surface, name: "SURFACE", value: p.skin.title().into(), k: at as f32 / (Skin::ALL.len() - 1) as f32 });
                out.push(Dial { knob: Knob::Paint, name: "PAINT", value: TINTS[p.tint as usize].0.into(), k: p.tint as f32 / (TINTS.len() - 1) as f32 });
            }
        }
        out.push(Dial { knob: Knob::Turn, name: "TURN", value: format!("{}", p.rot as u32 * 90), k: p.rot as f32 / 3.0 });
        out.push(Dial { knob: Knob::Grid, name: "GRID", value: format!("{:.1} M", GRIDS[self.grid] as f32 * 0.5), k: self.grid as f32 / 3.0 });
        out.push(Dial { knob: Knob::Chain, name: "CHAIN", value: if self.chain { "ON" } else { "OFF" }.into(), k: self.chain as i32 as f32 });
        out
    }

    fn twist(&mut self, by: i32, fast: bool) {
        let dials = self.dials();
        let Some(dial) = dials.get(self.knob) else { return };
        match dial.knob {
            Knob::Own(i) => {
                let param = &self.subject().kind.params()[i];
                let wide = (param.max - param.min) as i32;
                let step = if fast { (wide / 12).max(1) } else { 1 };
                let v = self.subject().p[i] as i32 + by * step;
                let v = if wide <= 1 { (v - param.min as i32).rem_euclid(wide + 1) + param.min as i32 } else { v.clamp(param.min as i32, param.max as i32) } as i16;
                self.adjust(|p| p.p[i] = v);
            }
            Knob::Surface => {
                let at = Skin::ALL.iter().position(|s| *s == self.subject().skin).unwrap_or(0) as i32;
                self.adjust(|p| p.skin = Skin::ALL[(at + by).rem_euclid(Skin::ALL.len() as i32) as usize]);
            }
            Knob::Paint => self.adjust(|p| p.tint = (p.tint as i32 + by).rem_euclid(TINTS.len() as i32) as u8),
            Knob::Turn if self.chosen.is_some() => self.adjust(|p| p.rot = (p.rot as i32 + by).rem_euclid(4) as u8),
            Knob::Turn => (0..if by > 0 { 1 } else { 3 }).for_each(|_| self.turn_hand()),
            Knob::Grid => self.grid = (self.grid as i32 + by).clamp(0, 3) as usize,
            Knob::Chain => self.chain = !self.chain,
        }
    }

    /// The smallest piece the cursor is in or on.
    fn under(&self) -> Option<usize> {
        let at = self.cursor.as_vec3() * 0.5;
        self.shapes
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                let off = (at - f.mid).abs() - f.half - Vec3::new(0.05, 0.6, 0.05);
                (off.max_element() <= 0.0).then_some((i, f.half.x * f.half.y.max(0.3) * f.half.z + f.of.pos().distance(at) * 0.01))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    fn place(&mut self) -> Result<(), &'static str> {
        let new = self.placed();
        if self.level.pieces.len() + new.len() > MAX_PIECES {
            return Err("THE LEVEL IS FULL");
        }
        self.mark();
        for p in &new {
            // There is one start and one goal; a second one moves the first.
            if matches!(p.kind, Kind::Start | Kind::Relic) {
                self.level.pieces.retain(|q| q.kind != p.kind);
            }
            self.level.pieces.retain(|q| q != p);
            self.level.pieces.push(*p);
        }
        let moved = !self.lifted.is_empty();
        self.lifted.clear();
        if self.chain && !moved && let [one] = new.as_slice() && let Some((at, rot)) = joint(one) {
            self.cursor = at;
            self.hand[0].rot = rot;
            self.joined = true;
            self.anchor = None;
        } else if moved {
            self.hand = vec![new[0]];
            self.hand[0].at = IVec3::ZERO;
        }
        Ok(())
    }

    /// The free end the piece in hand would click on to, with the mouse where it is.
    fn magnet(&self, flat: impl Fn(f32) -> Option<Vec3>) -> Option<(IVec3, u8)> {
        let [one] = self.hand.as_slice() else { return None };
        if !self.chain || !self.lifted.is_empty() || joint(one).is_none() {
            return None;
        }
        // (A little stickier once it is on.)
        let near = |end: &(IVec3, u8)| {
            let at = end.0.as_vec3() * 0.5;
            let hit = flat(at.y)?;
            let middle = at + (spin(IVec3::new(0, 0, -reach(one)), end.1).as_vec3() * 0.5);
            let far = hit.distance(at).min(hit.distance(middle));
            (far < if self.joined && self.cursor == end.0 { 3.6 } else { 2.8 }).then_some(far)
        };
        self.shapes
            .iter()
            .filter_map(|f| f.end)
            .filter_map(|end| near(&end).map(|far| (end, far)))
            .filter(|(end, _)| !self.shapes.iter().any(|f| f.end.is_some() && f.start == end.0))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(end, _)| end)
    }

    /// Everything whose point lies between two corners, taken in hand.
    fn gather(&mut self, a: IVec3, b: IVec3, cut: bool) -> usize {
        // Any height: columns are easier to aim at than boxes.
        let (lo, hi) = (a.min(b), a.max(b));
        let inside = |p: &Piece| {
            let (mid, _) = geometry::bounds(p);
            let at = (mid * 2.0).round().as_ivec3();
            (lo.x..=hi.x).contains(&at.x) && (lo.z..=hi.z).contains(&at.z)
        };
        let found: Vec<Piece> = self.level.pieces.iter().copied().filter(|p| inside(p) && p.kind != Kind::Start).collect();
        if found.is_empty() {
            return 0;
        }
        if cut {
            self.mark();
            self.level.pieces.retain(|p| !inside(p) || p.kind == Kind::Start);
            self.lifted = found.clone();
        }
        self.hand = found.iter().map(|p| Piece { at: p.at - self.cursor, ..*p }).collect();
        self.joined = false;
        found.len()
    }

    /// What still keeps it from being a level, if anything.
    pub fn missing(&self) -> Option<&'static str> {
        if !self.level.has(Kind::Start) {
            Some("NEEDS A START")
        } else if !self.level.has(Kind::Goal) {
            Some("NEEDS A GOAL")
        } else if self.level.par == 0 {
            Some("FINISH A TEST DRIVE TO SET ITS TIME")
        } else {
            None
        }
    }
}

/// Opens a level for editing.
#[derive(Message, Clone)]
pub struct Edit {
    pub file: String,
    pub level: Level,
}

#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Editing;

pub struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::together::Together>().init_resource::<crate::studio::Studio>().init_resource::<Editor>()
            .add_message::<Edit>()
            .add_systems(Update, (enter, come_back, edit, obey, crate::together::sync, show, preview, frames, grid_lines, look_on, crate::together::helpers, crate::studio::photograph, panel, whereabouts).chain().in_set(Editing).after(crate::race::Racing));
    }
}

fn enter(mut opened: MessageReader<Edit>, mut editor: ResMut<Editor>, mut scene: ResMut<Scene>, mut pages: ResMut<Pages>, mut run: ResMut<Run>, mut commands: Commands, racers: Query<Entity, With<Racer>>) {
    let Some(edit) = opened.read().last().cloned() else { return };
    editor.open(edit.file, edit.level);
    *scene = Scene::Edit;
    pages.close();
    for e in &racers {
        commands.entity(e).despawn();
    }
    for ghost in run.ghosts.drain(..) {
        commands.entity(ghost.body).despawn();
    }
}

/// A test drive ends when it is finished or paused: straight back to work.
fn come_back(
    mut commands: Commands,
    mut editor: ResMut<Editor>,
    mut scene: ResMut<Scene>,
    mut pages: ResMut<Pages>,
    mut profile: ResMut<Profile>,
    run: Res<Run>,
    racers: Query<Entity, With<Racer>>,
) {
    if *scene != Scene::Race || run.source != Source::Test {
        return;
    }
    let done = matches!(run.phase, Phase::Done(t) if t > 2.2);
    if !done && !pages.open() {
        return;
    }
    if let Some(ms) = run.outcome.as_ref().map(|o| o.ms).filter(|_| editor.tested_from_start) {
        let first = editor.level.par == 0;
        if first || ms < editor.level.par {
            editor.level.par = ms;
            editor.say(format!("AUTHOR TIME {}", clock(ms)));
        }
        if first {
            profile.built += 1;
            profile.save();
        }
        editor.save();
    }
    pages.close();
    for e in &racers {
        commands.entity(e).despawn();
    }
    editor.stale = true;
    *scene = Scene::Edit;
}

fn edit(
    scene: Res<Scene>,
    mut editor: ResMut<Editor>,
    inputs: Inputs,
    settings: Res<Settings>,
    time: Res<Time<Real>>,
    mut pages: ResMut<Pages>,
    mut speaker: ResMut<Speaker>,
    mut profile: ResMut<Profile>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Rig>>,
    screen: Res<UiScale>,
    touched: Query<(&Interaction, &Touch)>,
) {
    if *scene != Scene::Edit || pages.open() {
        if editor.drag != Drag::No {
            editor.drag = Drag::No;
        }
        return;
    }
    let ed = &mut *editor;
    ed.measure();
    let dt = time.delta_secs().min(0.1);
    ed.note.1 -= dt;
    ed.tuned += dt;
    ed.clicked.1 += dt;
    if ed.unsaved > 0.0 {
        ed.unsaved += dt;
        if ed.unsaved > 12.0 {
            ed.save();
        }
    }
    let map = &settings.controls;
    let hover = touched.iter().filter(|(i, _)| **i != Interaction::None).max_by_key(|(_, t)| **t != Touch::Panel).map(|(i, t)| (*i, *t));
    let click = inputs.mouse.just_pressed(MouseButton::Left);
    // ---- The mouse over the view, as in other editors: right button looks and flies, middle turns
    // or slides the view, left chooses and drags.
    let spot = windows.single().ok().and_then(|w| {
        let p = w.cursor_position()?;
        // (By where the docks are, as they are put up anew now and then and feel nothing for a moment.)
        let (s, size) = (screen.0, w.size());
        let inside = p.x > LEFT * s && p.x < size.x - RIGHT * s && p.y > TOP * s && p.y < size.y - LOW * s;
        let (camera, at) = cameras.iter().next()?;
        let k = camera.logical_target_size()? / size;
        let ray = camera.viewport_to_world(at, p * k).ok()?;
        Some((inside, p, ray, k, camera, at))
    });
    let over = hover.is_none() && spot.is_some_and(|s| s.0);
    let alt = inputs.keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let shifted = inputs.keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    if ed.drag == Drag::No && over {
        let was = ed.drag;
        if inputs.mouse.just_pressed(MouseButton::Right) {
            ed.drag = Drag::Fly;
        } else if inputs.mouse.just_pressed(MouseButton::Middle) {
            ed.drag = if inputs.keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) { Drag::Zoom } else if settings.edit_mouse == 1 || shifted { Drag::Pan } else { Drag::Orbit(MouseButton::Middle) };
        } else if click && alt {
            ed.drag = Drag::Orbit(MouseButton::Left);
        }
        if ed.drag != was {
            ed.dragged = 0.0;
            ed.goal = None;
        }
    }
    // Shift and F: flying without the button, until the same again, a click or escape.
    if inputs.keys.just_pressed(KeyCode::KeyF) && shifted || ed.free && (inputs.mouse.get_just_pressed().len() > 0 || inputs.keys.just_pressed(KeyCode::Escape)) {
        ed.free = !ed.free && ed.drag == Drag::No;
        (ed.drag, ed.dragged) = (if ed.free { Drag::Fly } else { Drag::No }, 10.0);
        ed.goal = None;
        return;
    }
    let button = match ed.drag {
        Drag::Fly if ed.free => None,
        Drag::No => None,
        Drag::Fly => Some(MouseButton::Right),
        Drag::Pan | Drag::Zoom => Some(MouseButton::Middle),
        Drag::Orbit(b) => Some(b),
        _ => Some(MouseButton::Left),
    };
    if ed.drag != Drag::No {
        ed.dragged += inputs.motion.delta.length();
    }
    if button.is_some_and(|b| !inputs.mouse.pressed(b)) {
        match ed.drag {
            // A right click puts away what is in hand.
            Drag::Fly if ed.dragged < 5.0 => {
                drop_hand(ed);
                ed.choose(None, false);
                ed.tool = Tool::Select;
                speaker.play(Fx::Back);
            }
            Drag::Slide(_, _, true) if ed.dragged < 5.0 => {
                if let Some((_, _, ray, ..)) = spot {
                    let met = ed.aimed(ray.origin, *ray.direction);
                    let next = met.iter().position(|m| Some(m.0) == ed.chosen).map(|n| met[(n + 1) % met.len()].0);
                    ed.choose(next.or(ed.chosen), false);
                    speaker.play(Fx::Accept);
                }
            }
            _ => {}
        }
        ed.drag = Drag::No;
    }
    let flying = ed.drag == Drag::Fly;
    // (A click on the view, not on a panel or the gap between two.)
    let by_mouse = click && over && !alt;
    let tap = match hover {
        Some((_, Touch::Tap(tap))) if click => Some(tap),
        _ => None,
    };
    // Holding the pad's shelf button gives the others a second meaning; a tap is still the shelf.
    let more = map.pad(Do::Shelf);
    let pads = |read: &dyn Fn(&Gamepad) -> bool| inputs.pads.iter().any(|(_, p, _)| read(p));
    let was_more = ed.more;
    ed.more = more.is_some_and(|b| pads(&|p| p.pressed(b)));
    if ed.more && !was_more {
        ed.used_more = false;
    }
    let tapped = was_more && !ed.more && !ed.used_more;
    let shift = ed.more;
    let just = |a: Do| {
        let fresh = !shift && !flying && inputs.with(Hold::Anything, |h| map.just_pressed(a, h));
        tap == Some(Tap::Do(a)) || if a == Do::Shelf { tapped || fresh && !pads(&|p| more.is_some_and(|b| p.just_pressed(b))) } else { fresh }
    };
    for (action, step) in [(Do::NextPiece, "ed-part"), (Do::LastPiece, "ed-part"), (Do::Place, "ed-place"), (Do::Turn, "ed-turn"), (Do::Raise, "ed-high"), (Do::Lower, "ed-high"), (Do::Shelf, "ed-shelf"), (Do::Undo, "ed-undo"), (Do::Test, "ed-test")] {
        if just(action) {
            ed.did.push(step);
        }
    }
    if ed.chosen.is_some() {
        ed.did.push("ed-choose");
    }
    if tap == Some(Tap::Skip) {
        ed.did.extend(STEPS.iter().map(|s| s.0));
    }
    for step in std::mem::take(&mut ed.did) {
        if !profile.seen.iter().any(|s| s == step) {
            profile.seen.push(step.into());
        }
    }
    if shift {
        let on = |a: Do| map.pad(a).is_some_and(|b| pads(&|p| p.just_pressed(b)));
        let mut used = true;
        if on(Do::Place) {
            ed.did.push("ed-test");
            ed.orders.push(Order::Test);
        } else if on(Do::Grab) {
            let to = if ed.tool == Tool::Select { Tool::Build } else { Tool::Select };
            drop_hand(ed);
            ed.choose(None, false);
            ed.tool = to;
        } else if on(Do::Turn) {
            ed.grid = (ed.grid + 1) % GRIDS.len();
        } else if on(Do::Delete) {
            ed.chain = !ed.chain;
        } else if on(Do::Undo) {
            ed.orders.push(Order::Redo);
        } else if on(Do::NextPiece) || on(Do::LastPiece) {
            let shelves = Kind::SHELVES.len();
            let to = (ed.shelf + if on(Do::NextPiece) { 1 } else { shelves - 1 }) % shelves;
            ed.did.push("ed-shelf");
            ed.take(to, 0);
        } else {
            used = false;
        }
        if used {
            ed.used_more = true;
            speaker.play(Fx::Accept);
        }
    }
    let down = |a: Do| inputs.with(Hold::Anything, |h| map.pressed(a, h));
    let key = |k: KeyCode| inputs.keys.pressed(k);
    let control = inputs.keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::SuperLeft]);
    let fast = down(Do::Fast);

    // ---- Looking around.
    let mut turn = inputs.turning(Hold::Anything, &settings) * dt;
    if shift && turn != Vec2::ZERO {
        // With the shelf button held, up and down go nearer and further.
        ed.distance = (ed.distance * (1.0 - turn.y)).clamp(5.0, 160.0);
        ed.used_more = true;
        turn.y = 0.0;
    }
    if ed.looked < 0.6 {
        ed.looked += turn.length();
        if ed.looked >= 0.6 {
            ed.did.push("ed-look");
        }
    }
    if turn != Vec2::ZERO {
        ed.goal = None;
    }
    let from = ed.focus + eye(ed.turned(), ed.distance);
    let (dx, dy) = inputs.motion.delta.into();
    match ed.drag {
        Drag::Fly | Drag::Orbit(_) if ed.dragged > 3.0 => {
            let way = |swapped: bool| if swapped { -1.0 } else { 1.0 };
            turn += Vec2::new(dx * way(settings.mouse_swap_x), -dy * way(settings.mouse_swap_y)) * 0.005 * settings.camera_speed;
            ed.follow = false;
            if turn.length() > 0.01 {
                ed.did.push("ed-look");
            }
        }
        Drag::Zoom => {
            ed.distance = (ed.distance * 1.008f32.powf(dy)).clamp(3.0, 200.0);
            ed.follow = false;
        }
        Drag::Pan if ed.dragged > 3.0 => {
            // What is under the mouse stays under it.
            let height = windows.single().map_or(720.0, |w| w.height());
            let px = 2.0 * ed.distance * (FIELD * 0.5).tan() / height;
            let look = ed.turned();
            ed.focus += look * Vec3::new(-dx, dy, 0.0) * px;
            ed.follow = false;
        }
        _ => {}
    }
    ed.yaw -= turn.x;
    ed.pitch = (ed.pitch - turn.y).clamp(-1.5, 1.5);
    // Lines or pixels, whichever the wheel or pad speaks.
    let wheel = match inputs.scroll.unit {
        bevy::input::mouse::MouseScrollUnit::Line => inputs.scroll.delta.y,
        bevy::input::mouse::MouseScrollUnit::Pixel => inputs.scroll.delta.y / 40.0,
    }
    .clamp(-3.0, 3.0);
    if flying {
        // The eye stays put while it looks about, and flies with the keys.
        ed.focus = from - eye(ed.turned(), ed.distance);
        let axis = |a: KeyCode, b: KeyCode| key(b) as i8 as f32 - key(a) as i8 as f32;
        let go = Vec3::new(axis(KeyCode::KeyA, KeyCode::KeyD), axis(KeyCode::KeyQ, KeyCode::KeyE), axis(KeyCode::KeyW, KeyCode::KeyS));
        if go != Vec3::ZERO {
            let go = ed.turned() * Vec3::new(go.x, 0.0, go.z) + Vec3::Y * go.y;
            ed.focus += go.normalize_or_zero() * ed.fly_speed * if shifted { 3.0 } else { 1.0 } * dt;
            ed.follow = false;
            ed.dragged += 10.0;
        }
        ed.fly_speed = (ed.fly_speed * 1.15f32.powf(wheel)).clamp(2.0, 120.0);
    }
    ed.focus = ed.focus.clamp(Vec3::splat(-2000.0), Vec3::splat(2000.0));

    // ---- Moving the cursor.
    let grid = GRIDS[ed.grid];
    // (Letters are for tools; the arrows alone are for knobs.)
    let walk = [KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::ArrowLeft, KeyCode::ArrowRight].map(|k| shifted && key(k) && !flying);
    let stick = inputs.stick(Hold::Anything, false, &settings);
    ed.held = if walk.contains(&true) || stick.length() > 0.3 { ed.held + dt } else { 0.0 };
    if let Some(way) = ed.walk.step(walk, stick, dt) {
        let quarter = (ed.yaw / FRAC_PI_2).round() as i32;
        let v = match way {
            Direction::Up => IVec3::NEG_Z,
            Direction::Down => IVec3::Z,
            Direction::Left => IVec3::NEG_X,
            Direction::Right => IVec3::X,
        };
        ed.did.push("ed-move");
        (ed.live, ed.follow, ed.pointed, ed.goal) = (false, true, None, None);
        let far = if fast && !shifted { 4 } else if ed.held > 0.9 { 2 } else { 1 };
        let step = spin(v, quarter.rem_euclid(4) as u8) * grid * far;
        ed.cursor += step;
        if ed.tool == Tool::Select && let Some(i) = ed.chosen {
            // A chosen piece goes along.
            ed.adjust(|p| p.at += step);
            ed.cursor = ed.level.pieces[i].at;
        }
        ed.joined = false;
    }
    for (action, by) in [(Do::Raise, 1), (Do::Lower, -1)] {
        if just(action) {
            let by = by * if fast { 8 } else { grid.min(2) };
            if let Some(i) = ed.chosen {
                // (A chosen piece itself, not the empty air.)
                ed.adjust(|p| p.at.y += by);
                ed.cursor.y = ed.level.pieces[i].at.y;
            } else {
                ed.cursor.y += by;
            }
            ed.joined = false;
            ed.follow |= !ed.live;
        }
    }
    if inputs.motion.delta != Vec2::ZERO && over && ed.drag == Drag::No {
        (ed.live, ed.follow) = (true, false);
    }
    if ed.live && let Some((_, p, ray, k, camera, at)) = spot {
        let (origin, along) = (ray.origin, *ray.direction);
        let met = if over && !ed.looking() { ed.aimed(origin, along) } else { Vec::new() };
        ed.pointed = met.first().map(|m| m.0);
        let horizon = (ed.distance * 5.0).max(60.0);
        let flat = |y: f32| {
            let t = (y - origin.y) / along.y;
            (t > 0.0 && t < horizon).then(|| origin + along * t)
        };
        let snap = |v: f32| (v * 2.0 / grid as f32).round() as i32 * grid;
        let building = ed.tool == Tool::Build || ed.area != Area::No;
        if building && over && ed.drag == Drag::No && inputs.motion.delta != Vec2::ZERO && let Some(hit) = flat(ed.cursor.y as f32 * 0.5) {
            let to = IVec3::new(snap(hit.x), ed.cursor.y, snap(hit.z));
            ed.did.push("ed-move");
            let end = ed.magnet(flat);
            let anchored = ed.joined && ed.anchor.is_none_or(|a| (to - a).as_vec3().length() <= 6.0);
            if let Some((at, rot)) = end {
                // Near the end of another piece it clicks on to that.
                if ed.cursor != at || !ed.joined {
                    if ed.loose.is_none() {
                        ed.loose = Some((ed.cursor.y, ed.hand[0].rot));
                    }
                    (ed.cursor, ed.joined, ed.hand[0].rot) = (at, true, rot);
                }
                ed.anchor = Some(IVec3::splat(i32::MAX / 4));
            } else if !anchored && let Some((y, rot)) = ed.loose.take() {
                // Off again: as high and turned as it was.
                (ed.cursor.y, ed.hand[0].rot, ed.joined) = (y, rot, false);
            }
            // A joined piece stays put until the mouse clearly goes somewhere else.
            let anchor = *ed.anchor.get_or_insert(to);
            if end.is_none() && ed.loose.is_none() && to != ed.cursor && (!ed.joined || (to - anchor).as_vec3().length() > 6.0) {
                ed.cursor = to;
                ed.joined = false;
            }
        }
        // Taking hold of something placed.
        if by_mouse && !building && ed.lifted.is_empty() {
            let arrows = ed.chosen.and_then(|i| ed.level.pieces.get(i)).map(|c| (c.at, c.pos())).and_then(|(cell, base)| {
                let see = |v: Vec3| camera.world_to_viewport(at, v).ok().map(|v| v / k);
                let long = arrow(ed.distance);
                (0..3)
                    .filter_map(|axis| {
                        let way = Vec3::AXES[axis];
                        let (a, b) = (see(base + way * long * 0.25)?, see(base + way * long * 1.2)?);
                        let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1.0)).clamp(0.0, 1.0);
                        let off = p.distance(a + (b - a) * t);
                        (off < 11.0).then_some((off, axis))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .and_then(|(_, axis)| {
                        let held = along_line(base, Vec3::AXES[axis], origin, along)?;
                        let piece = ed.subject();
                        match ed.grip {
                            Grip::Move => Some(Drag::Arrow(axis, held, cell)),
                            Grip::Turn => None,
                            Grip::Size => sized(piece, axis).map(|n| Drag::Size(axis, held.max(0.2), n, piece.p[n])),
                        }
                    })
            });
            ed.dragged = 0.0;
            if let Some(drag) = arrows {
                ed.drag = drag;
            } else if let Some(&(i, t)) = met.iter().find(|m| Some(m.0) == ed.chosen).or(met.first()) {
                let again = ed.chosen == Some(i);
                if !again {
                    ed.choose(Some(i), false);
                    speaker.play(Fx::Accept);
                }
                // (The first press only chooses: nobody shoves a whole floor by mistake.)
                ed.drag = if !again { Drag::No } else if ed.grip == Grip::Turn { Drag::Turn(0.0, ed.level.pieces[i].rot) } else { Drag::Slide(origin + along * t, ed.level.pieces[i].at, again) };
            } else if ed.chosen.is_some() {
                ed.choose(None, false);
                speaker.play(Fx::Back);
            }
            ed.tuned = 9.0;
        }
        // X, Y and Z keep it to one direction; escape puts it back.
        if let Drag::Slide(_, cell, _) | Drag::Arrow(_, _, cell) = ed.drag {
            for (axis, k) in [KeyCode::KeyX, KeyCode::KeyY, KeyCode::KeyZ].into_iter().enumerate() {
                if inputs.keys.just_pressed(k) && !control && let Some(held) = along_line(cell.as_vec3() * 0.5, Vec3::AXES[axis], origin, along) {
                    ed.drag = Drag::Arrow(axis, held, cell);
                    ed.dragged = 10.0;
                }
            }
            if inputs.keys.just_pressed(KeyCode::Escape) {
                if let Some(i) = ed.chosen && ed.level.pieces[i].at != cell {
                    ed.orders.push(Order::Undo);
                }
                ed.drag = Drag::No;
                return;
            }
        }
        // And moving it.
        let to = match ed.drag {
            Drag::Slide(hold, cell, _) if ed.dragged >= 5.0 && along.y.abs() > 0.04 => flat(hold.y).map(|h| cell + IVec3::new(snap(h.x - hold.x), 0, snap(h.z - hold.z))),
            Drag::Arrow(axis, held, cell) if ed.dragged >= 3.0 => along_line(cell.as_vec3() * 0.5, Vec3::AXES[axis], origin, along).filter(|s| (s - held).abs() < 400.0).map(|s| {
                let mut to = cell;
                to[axis] += snap(s - held);
                to
            }),
            _ => None,
        };
        if let Some(to) = to && let Some(i) = ed.chosen && ed.level.pieces.get(i).is_some_and(|c| c.at != to) {
            // One undo takes back the whole way.
            if let Drag::Slide(_, cell, _) | Drag::Arrow(_, _, cell) = ed.drag && ed.level.pieces[i].at == cell && ed.tuned > 1.0 {
                ed.mark();
            }
            ed.tuned = 0.0;
            ed.level.pieces[i].at = to;
            ed.level.par = 0;
            ed.stale = true;
            ed.unsaved += 0.001;
            ed.cursor = to;
        }
        if matches!(ed.drag, Drag::Slide(..) | Drag::Arrow(..)) && ed.tuned < 9.0 {
            ed.tuned = 0.0;
        }
    }
    if let Drag::Turn(gone, rot) = &mut ed.drag {
        *gone += dx;
        let to = (*rot as i32 + (*gone / 55.0).round() as i32).rem_euclid(4) as u8;
        if ed.subject().rot != to {
            ed.adjust(|p| p.rot = to);
            speaker.play(Fx::Turn);
        }
    }
    if let Drag::Size(axis, held, n, was) = ed.drag && let Some((_, _, ray, ..)) = spot {
        // As many times as large as the handle is further out.
        let param = &ed.subject().kind.params()[n];
        if let Some(s) = along_line(ed.subject().pos(), Vec3::AXES[axis], ray.origin, *ray.direction) {
            let to = (was as f32 * (s / held).clamp(0.02, 50.0) / grid as f32).round() as i32 * grid;
            let to = to.clamp(param.min as i32, param.max as i32) as i16;
            if ed.dragged > 3.0 && ed.subject().p[n] != to {
                ed.adjust(|p| p.p[n] = to);
                speaker.play(Fx::Knob);
            }
        }
    }
    if matches!(ed.drag, Drag::Turn(..) | Drag::Size(..) | Drag::Knob(_)) {
        // (However long it takes, one undo.)
        ed.tuned = ed.tuned.min(if ed.tuned < 1.0 { 0.0 } else { 9.0 });
    }
    if let Drag::Knob(gone) = &mut ed.drag {
        *gone += dx;
        let steps = (*gone / 9.0) as i32;
        *gone -= steps as f32 * 9.0;
        if steps != 0 {
            ed.did.push("ed-knob");
            (0..steps.abs().min(12)).for_each(|_| ed.twist(steps.signum(), fast));
            speaker.play(Fx::Knob);
        }
    }

    // ---- Knobs: d-pad or arrows, or the wheel over a dial.
    let arrows = [(KeyCode::ArrowUp, GamepadButton::DPadUp), (KeyCode::ArrowDown, GamepadButton::DPadDown), (KeyCode::ArrowLeft, GamepadButton::DPadLeft), (KeyCode::ArrowRight, GamepadButton::DPadRight)]
        .map(|(k, b)| key(k) && !flying && !shifted || inputs.pads.iter().any(|(_, p, _)| p.pressed(b)));
    let count = ed.dials().len();
    ed.knob = ed.knob.min(count - 1);
    match ed.turn.step(arrows, Vec2::ZERO, dt) {
        Some(Direction::Up) => {
            ed.knob = (ed.knob + count - 1) % count;
            speaker.play(Fx::Move);
        }
        Some(Direction::Down) => {
            ed.knob = (ed.knob + 1) % count;
            speaker.play(Fx::Move);
        }
        Some(way) => {
            ed.did.push("ed-knob");
            ed.twist(if way == Direction::Left { -1 } else { 1 }, fast);
            speaker.play(Fx::Knob);
        }
        None => {}
    }
    match hover {
        Some((state, Touch::Dial(i))) => {
            if state == Interaction::Pressed && inputs.mouse.just_pressed(MouseButton::Left) {
                ed.knob = i;
                ed.drag = Drag::Knob(0.0);
                ed.dragged = 0.0;
            }
            if wheel != 0.0 {
                ed.knob = i;
                ed.did.push("ed-knob");
                ed.twist(wheel.signum() as i32, fast);
                speaker.play(Fx::Knob);
            }
        }
        Some((Interaction::Pressed, Touch::Shelf(i))) if inputs.mouse.just_pressed(MouseButton::Left) => {
            ed.take(i, 0);
            speaker.play(Fx::Move);
        }
        Some((Interaction::Pressed, Touch::Slot(i))) if inputs.mouse.just_pressed(MouseButton::Left) => {
            let shelf = ed.shelf;
            ed.take(shelf, i);
            speaker.play(Fx::Move);
        }
        Some((_, Touch::Row(i))) => {
            if click {
                // Once chooses it and leaves the view alone; twice goes there.
                drop_hand(ed);
                ed.choose(Some(i), false);
                ed.follow = false;
                if ed.clicked.0 == i && ed.clicked.1 < 0.45 {
                    ed.look_at_it();
                }
                ed.clicked = (i, 0.0);
                speaker.play(Fx::Accept);
            }
            if wheel != 0.0 {
                ed.scroll = (ed.scroll as i32 - wheel.signum() as i32 * 3).clamp(0, ed.level.pieces.len().saturating_sub(ROWS) as i32) as usize;
            }
        }
        // With shift the wheel is for height.
        None if wheel != 0.0 && over && shifted && !flying => {
            let by = wheel.signum() as i32 * grid.min(2);
            if ed.chosen.is_some() { ed.adjust(|p| p.at.y += by) } else { ed.cursor.y += by }
            (ed.joined, ed.loose) = (false, None);
            ed.did.push("ed-high");
        }
        None if wheel != 0.0 && over && !flying => {
            ed.distance = (ed.distance * 0.88f32.powf(wheel)).clamp(3.0, 200.0);
            ed.goal = None;
        }
        _ => {}
    }
    if key(KeyCode::Equal) || key(KeyCode::Minus) {
        ed.distance = (ed.distance * (1.0 + if key(KeyCode::Minus) { dt } else { -dt })).clamp(5.0, 160.0);
    }

    // ---- Choosing pieces.
    let kinds = Kind::SHELVES[ed.shelf].1.len();
    let several = ed.level.pieces.len();
    if ed.tool == Tool::Select && (just(Do::NextPiece) || just(Do::LastPiece)) && several > 0 {
        // Choosing: through the scene list.
        let at = ed.chosen.map_or(0, |i| if just(Do::NextPiece) { (i + 1) % several } else { (i + several - 1) % several });
        ed.choose(Some(at), true);
        speaker.play(Fx::Move);
    } else if just(Do::NextPiece) || just(Do::LastPiece) {
        // Past the end of a shelf comes the next shelf.
        let shelves = Kind::SHELVES.len();
        if just(Do::NextPiece) {
            if ed.slot + 1 < kinds { ed.take(ed.shelf, ed.slot + 1) } else { ed.take(ed.shelf + 1, 0) }
        } else if ed.slot > 0 {
            ed.take(ed.shelf, ed.slot - 1);
        } else {
            let shelf = (ed.shelf + shelves - 1) % shelves;
            ed.take(shelf, Kind::SHELVES[shelf].1.len() - 1);
        }
        speaker.play(Fx::Move);
    }
    if just(Do::Shelf) {
        ed.take(ed.shelf + 1, 0);
        speaker.play(Fx::Accept);
    }

    // ---- Doing things.
    // (A click counts over the view alone; a key wherever the mouse is resting.)
    let clear = if click { by_mouse } else { ed.drag == Drag::No };
    if just(Do::Focus) && !control && !shifted {
        ed.look_at_it();
    }
    match tap {
        Some(Tap::Tool(tool)) => {
            drop_hand(ed);
            ed.choose(None, false);
            ed.tool = tool;
            speaker.play(Fx::Accept);
            return;
        }
        Some(Tap::Order(order)) => {
            ed.orders.push(order);
            return;
        }
        Some(Tap::Grip(grip)) => take_grip(ed, grip),
        Some(Tap::Snap) => ed.grid = (ed.grid + 1) % GRIDS.len(),
        Some(Tap::Chain) => ed.chain = !ed.chain,
        Some(Tap::Lines) => ed.lines = !ed.lines,
        _ => {}
    }
    if !control && !flying && ed.drag == Drag::No {
        use KeyCode as K;
        for (k, grip) in [(K::KeyQ, Grip::Move), (K::KeyW, Grip::Move), (K::KeyR, Grip::Size)] {
            if inputs.keys.just_pressed(k) {
                take_grip(ed, grip);
                speaker.play(Fx::Accept);
            }
        }
        if inputs.keys.just_pressed(K::KeyB) && ed.tool == Tool::Select {
            ed.choose(None, false);
            ed.tool = Tool::Build;
            speaker.play(Fx::Accept);
        }
        if inputs.keys.just_pressed(K::KeyY) {
            // Fine steps, or back to the grid.
            if ed.grid == 0 { ed.grid = ed.coarse.max(1) } else { (ed.coarse, ed.grid) = (ed.grid, 0) }
            speaker.play(Fx::Move);
        }
        if inputs.keys.just_pressed(K::F6) {
            ed.orders.push(Order::TestHere);
            return;
        }
        // The number pad looks from the front, the right and above; with alt from the other side.
        for (k, yaw, pitch) in [(K::Numpad1, 0.0, 0.0), (K::Numpad3, FRAC_PI_2, 0.0), (K::Numpad7, 0.0, 1.5)] {
            if inputs.keys.just_pressed(k) {
                (ed.yaw, ed.pitch) = if !alt { (yaw, pitch) } else if pitch > 0.0 { (yaw, -pitch) } else { (yaw + PI, pitch) };
                ed.follow = false;
            }
        }
    }
    if just(Do::Tools) && !pads(&|p| p.get_just_pressed().next().is_some()) && tap.is_none() {
        // Escape lets go of one thing after another; with nothing left it is the menu.
        if ed.tool == Tool::Build || ed.area != Area::No || !ed.lifted.is_empty() || ed.chosen.is_some() {
            drop_hand(ed);
            ed.choose(None, false);
            ed.tool = Tool::Select;
            speaker.play(Fx::Back);
        } else {
            pages.push(Page::Tools);
            speaker.play(Fx::Accept);
        }
        return;
    }
    if just(Do::Tools) {
        if ed.tool == Tool::Select && tap.is_none() {
            ed.choose(None, false);
            ed.tool = Tool::Build;
            speaker.play(Fx::Back);
        } else if ed.area != Area::No || !ed.lifted.is_empty() || ed.hand.len() > 1 {
            drop_hand(ed);
            speaker.play(Fx::Back);
        } else {
            pages.push(Page::Tools);
            speaker.play(Fx::Accept);
        }
        return;
    }
    if control {
        if inputs.keys.just_pressed(KeyCode::KeyZ) {
            ed.orders.push(if shifted { Order::Redo } else { Order::Undo });
        } else if inputs.keys.just_pressed(KeyCode::KeyY) {
            ed.orders.push(Order::Redo);
        } else if inputs.keys.just_pressed(KeyCode::KeyS) {
            ed.orders.push(Order::Save);
        } else if inputs.keys.just_pressed(KeyCode::KeyA) {
            ed.choose(None, false);
            ed.tool = Tool::Build;
        } else if inputs.keys.just_pressed(KeyCode::KeyD) && let Some(i) = ed.chosen {
            // Another one in the same place, chosen, to be dragged off.
            if ed.level.pieces.len() >= MAX_PIECES {
                ed.say("THE LEVEL IS FULL");
                speaker.play(Fx::Deny);
            } else if !matches!(ed.level.pieces[i].kind, Kind::Start | Kind::Relic) {
                ed.mark();
                let copy = ed.level.pieces[i];
                ed.level.pieces.push(copy);
                ed.choose(Some(ed.level.pieces.len() - 1), false);
                ed.say("ANOTHER ONE. DRAG IT AWAY");
                speaker.play(Fx::Took);
            }
        } else if inputs.keys.any_just_pressed([KeyCode::KeyC, KeyCode::KeyX]) && let Some(i) = ed.chosen {
            ed.copied = Some(ed.level.pieces[i]);
            if inputs.keys.just_pressed(KeyCode::KeyX) {
                ed.mark();
                ed.level.pieces.remove(i);
                ed.choose(None, false);
            }
            speaker.play(Fx::Took);
        } else if inputs.keys.just_pressed(KeyCode::KeyV) && let Some(p) = ed.copied {
            hold(ed, p);
            speaker.play(Fx::Took);
        }
        return;
    }
    if just(Do::Undo) {
        ed.orders.push(Order::Undo);
    }
    if just(Do::Redo) {
        ed.orders.push(Order::Redo);
    }
    if just(Do::Test) {
        ed.orders.push(Order::Test);
        return;
    }
    if just(Do::Turn) && ed.tool == Tool::Select && ed.grip != Grip::Turn && !pads(&|p| p.get_just_pressed().next().is_some()) {
        // The first press is for the tool, as in other editors; from then on each is a quarter.
        take_grip(ed, Grip::Turn);
        speaker.play(Fx::Accept);
    } else if just(Do::Turn) {
        if ed.chosen.is_some() { ed.adjust(|p| p.rot = (p.rot + 1) % 4) } else { ed.turn_hand() }
        speaker.play(Fx::Turn);
    }
    match ed.area {
        Area::First if just(Do::Place) && clear => {
            ed.area = Area::Second(ed.cursor);
            speaker.play(Fx::Accept);
            return;
        }
        Area::Second(a) if (just(Do::Place) || just(Do::Grab)) && clear => {
            let cut = just(Do::Grab);
            let n = ed.gather(a, ed.cursor, cut);
            ed.area = Area::No;
            ed.say(if n == 0 { "NOTHING THERE".into() } else { format!("{n} PIECES {}", if cut { "LIFTED" } else { "COPIED" }) });
            speaker.play(if n == 0 { Fx::Deny } else { Fx::Accept });
            return;
        }
        Area::No => {}
        _ => return,
    }
    let under = if ed.live { ed.pointed } else { ed.under() };
    if ed.tool == Tool::Select && ed.lifted.is_empty() {
        let chosen = ed.chosen.or(under);
        if just(Do::Place) && clear && !click {
            // (Again: lets go of it.)
            let under = under.filter(|_| ed.chosen.is_none());
            ed.choose(under, false);
            speaker.play(if under.is_some() { Fx::Accept } else { Fx::Back });
        } else if let Some(i) = chosen && (just(Do::Delete) || inputs.keys.just_pressed(KeyCode::Backspace)) {
            ed.mark();
            ed.level.pieces.remove(i);
            ed.choose(None, false);
            speaker.play(Fx::Erase);
        } else if let Some(i) = chosen && (just(Do::Grab) || just(Do::Pick)) {
            take_up(ed, i, just(Do::Grab));
            speaker.play(Fx::Took);
        }
        return;
    }
    if just(Do::Place) && clear {
        // With the mouse the next one stays with the mouse; with keys it goes on from the end.
        let here = (ed.cursor, ed.hand[0].rot, ed.joined);
        let moving = !ed.lifted.is_empty();
        match ed.place() {
            Ok(()) => {
                if click && !moving {
                    (ed.cursor, ed.hand[0].rot, ed.joined) = here;
                } else if !click {
                    (ed.live, ed.follow) = (false, true);
                }
                speaker.play(Fx::Place);
            }
            Err(why) => {
                ed.say(why);
                speaker.play(Fx::Deny);
            }
        }
    }
    if just(Do::Delete) {
        if !ed.lifted.is_empty() || ed.hand.len() > 1 {
            // (What was lifted is thrown away.)
            ed.lifted.clear();
            ed.hand.truncate(1);
            ed.hand[0].at = IVec3::ZERO;
            speaker.play(Fx::Erase);
        } else if let Some(i) = under {
            ed.mark();
            ed.level.pieces.remove(i);
            speaker.play(Fx::Erase);
        }
    }
    if let Some(i) = under
        && (just(Do::Grab) || just(Do::Pick))
        && ed.lifted.is_empty()
    {
        // Grabbing shows a piece's knobs first; once more picks it up.
        if just(Do::Grab) { ed.choose(Some(i), false) } else { take_up(ed, i, false) }
        speaker.play(Fx::Took);
    }
}

/// Takes a placed piece in hand: to move it, or another one like it.
fn take_up(ed: &mut Editor, i: usize, lift: bool) {
    let p = ed.level.pieces[i];
    ed.loose = None;
    ed.choose(None, false);
    ed.tool = Tool::Build;
    if lift {
        ed.mark();
        ed.level.pieces.remove(i);
        ed.lifted = vec![p];
        ed.cursor = p.at;
    }
    ed.hand = vec![Piece { at: IVec3::ZERO, ..p }];
    ed.joined = false;
    ed.knob = 0;
    if let Some((shelf, slot)) = Kind::SHELVES.iter().enumerate().find_map(|(s, (_, kinds))| kinds.iter().position(|k| *k == p.kind).map(|n| (s, n))) {
        (ed.shelf, ed.slot) = (shelf, slot);
    }
}

/// A copy of this piece in hand.
fn hold(ed: &mut Editor, p: Piece) {
    drop_hand(ed);
    ed.choose(None, false);
    ed.tool = Tool::Build;
    ed.hand = vec![Piece { at: IVec3::ZERO, ..p }];
    (ed.joined, ed.loose, ed.knob) = (false, None, 0);
}

/// To the handles that move, turn or size, keeping what is chosen.
fn take_grip(ed: &mut Editor, grip: Grip) {
    if ed.tool == Tool::Build {
        drop_hand(ed);
        ed.choose(None, false);
    }
    (ed.tool, ed.grip) = (Tool::Select, grip);
}

fn drop_hand(ed: &mut Editor) {
    if !ed.lifted.is_empty() {
        let back = std::mem::take(&mut ed.lifted);
        ed.level.pieces.extend(back);
        ed.stale = true;
    }
    ed.area = Area::No;
    ed.hand.truncate(1);
    ed.hand[0].at = IVec3::ZERO;
}

fn obey(
    mut editor: ResMut<Editor>,
    mut launch: MessageWriter<Launch>,
    mut pages: ResMut<Pages>,
    mut speaker: ResMut<Speaker>,
    mut scene: ResMut<Scene>,
    mut club: ResMut<crate::online::Club>,
) {
    for order in std::mem::take(&mut editor.orders) {
        let ed = &mut *editor;
        match order {
            Order::Test | Order::TestHere => {
                drop_hand(ed);
                if !ed.level.has(Kind::Start) {
                    ed.say("PLACE A START FIRST");
                    speaker.play(Fx::Deny);
                    continue;
                }
                ed.save();
                ed.tested_from_start = order == Order::Test;
                let from = (order == Order::TestHere).then(|| (ed.cursor.as_vec3() * 0.5, ed.hand[0].rot));
                launch.write(Launch { source: Source::Test, level: ed.level.clone(), players: vec![Hold::Anything], from, again: false });
                pages.close();
            }
            Order::Undo | Order::Redo => {
                drop_hand(ed);
                let done = ed.step_back(order == Order::Redo);
                speaker.play(if done { Fx::Turn } else { Fx::Deny });
            }
            Order::SelectArea => {
                ed.area = Area::First;
                pages.close();
            }
            Order::Mirror => {
                ed.hand.iter_mut().for_each(|p| *p = mirrored(*p));
                pages.close();
                speaker.play(Fx::Turn);
            }
            Order::Stamp(i) => {
                let rot = ed.hand[0].rot;
                ed.hand = stamp(i);
                for _ in 0..rot {
                    ed.turn_hand();
                }
                pages.close();
                speaker.play(Fx::Took);
            }
            Order::Copy => {
                let done = crate::clipboard::copy(&ed.level.to_share());
                ed.say(if done { "SHARE CODE COPIED" } else { "NO CLIPBOARD HERE" });
                pages.close();
                speaker.play(if done { Fx::Accept } else { Fx::Deny });
            }
            Order::Save => {
                let done = ed.save();
                ed.say(if done { "SAVED" } else { "COULD NOT SAVE" });
            }
            Order::Exit => {
                drop_hand(ed);
                ed.save();
                *scene = Scene::Menu;
                if club.building {
                    club.stop_building();
                    pages.home(Page::Room);
                } else {
                    pages.home(Page::Title);
                    pages.push(Page::Workshop(crate::menus::Aim::Solo));
                }
            }
        }
    }
}

/// Puts the level on show again after a change, and keeps its machines running.
fn show(mut editor: ResMut<Editor>, mut stage: ResMut<Stage>, scene: Res<Scene>, time: Res<Time>, mut owed: Local<f32>) {
    if *scene != Scene::Edit {
        editor.stale = true;
        return;
    }
    if editor.stale {
        editor.stale = false;
        editor.measure();
        let (tick, now) = (stage.world.tick, stage.time);
        stage.show(&editor.level, 1, true);
        stage.world = CourseWorld { tick, ..default() };
        stage.time = now;
    }
    *owed += time.delta_secs().min(0.1);
    while *owed >= DT {
        *owed -= DT;
        stage.world.advance();
    }
    stage.time = stage.world.time();
}

#[derive(Component)]
struct Shown(Vec<Piece>, u8);

/// The hand, drawn where it would go.
fn preview(
    mut commands: Commands,
    editor: Res<Editor>,
    scene: Res<Scene>,
    stage: Res<Stage>,
    mut kit: ResMut<Kit>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut shown: Query<(Entity, &Shown, &mut Transform)>,
    time: Res<Time>,
) {
    if *scene != Scene::Edit || editor.area != Area::No || editor.tool == Tool::Select {
        for (e, ..) in &shown {
            commands.entity(e).despawn();
        }
        return;
    }
    let placed = editor.placed();
    let base = placed[0].at;
    // It hovers a little, so it is plain what is not there yet.
    let lift = 0.10 + 0.06 * (time.elapsed_secs() * 5.0).sin();
    let at = Transform::from_translation(base.as_vec3() * 0.5 + Vec3::Y * lift);
    let mut pieces = placed;
    pieces.iter_mut().for_each(|p| p.at -= base);
    let mut current = false;
    for (e, had, mut place) in &mut shown {
        if had.0 == pieces && had.1 == editor.level.world {
            *place = at;
            current = true;
        } else {
            commands.entity(e).despawn();
        }
    }
    if current {
        return;
    }
    let root = commands.spawn((Shown(pieces.clone(), editor.level.world), at, Visibility::default())).id();
    let mut b = Builder { commands: &mut commands, kit: &mut kit, meshes: &mut meshes, materials: &mut materials, images: &mut images, root };
    let accent = look(editor.level.world).ui;
    let mut lamps = 80;
    for p in &pieces {
        model(&mut b, p, &stage, &mut lamps);
        // Where a platform goes to.
        let far = match p.kind {
            Kind::Mover => Vec3::new(p.m(2), p.m(3), -p.m(4)),
            Kind::Lift | Kind::Pillar => Vec3::Y * p.m(2),
            _ => continue,
        };
        let there = b.veil(accent, 0.22);
        let cube = b.kit.cube.clone();
        b.add(&cube, there, p.transform() * Transform::from_translation(far - Vec3::Y * 0.25).with_scale(Vec3::new(p.m(0), 0.5, p.m(1))));
    }
}

#[derive(Component)]
struct Frame;

/// Outlines: what is under the cursor, the area being chosen, and the cursor itself.
fn frames(
    mut commands: Commands,
    editor: Res<Editor>,
    scene: Res<Scene>,
    mut kit: ResMut<Kit>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    old: Query<Entity, With<Frame>>,
    mut last: Local<Option<(IVec3, [usize; 2], bool, usize, [u32; 2])>>,
) {
    let on = *scene == Scene::Edit;
    let select = editor.tool == Tool::Select;
    let under = if !on || editor.looking() { None } else if editor.live { editor.pointed } else { editor.under() };
    // Choosing with the mouse needs no cursor of its own.
    let ring = !(select && editor.live && editor.area == Area::No);
    let long = arrow((editor.distance * 2.0).round() * 0.5);
    let key = (editor.cursor, [under, editor.chosen].map(|i| i.unwrap_or(usize::MAX)), on, editor.level.pieces.len() * 1000 + editor.chosen.map_or(0, |_| editor.subject().p.iter().map(|v| *v as i32 + 200).sum::<i32>() as usize % 997) * 4 + matches!(editor.area, Area::Second(_)) as usize * 2 + (editor.area != Area::No) as usize, [long.to_bits(), ring as u32 + editor.grip as u32 * 2 + editor.subject().rot as u32 * 8]);
    if *last == Some(key) {
        return;
    }
    *last = Some(key);
    for e in &old {
        commands.entity(e).despawn();
    }
    if !on {
        return;
    }
    let mut outline = |mid: Vec3, half: Vec3, color: Vec3, thick: f32| {
        let paint = kit.glow(&mut materials, color, 3.0);
        for axis in 0..3 {
            for (s, t) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let mut at = mid;
                let mut size = Vec3::splat(thick);
                size[axis] = half[axis] * 2.0;
                at[(axis + 1) % 3] += half[(axis + 1) % 3] * s;
                at[(axis + 2) % 3] += half[(axis + 2) % 3] * t;
                commands.spawn((Frame, Mesh3d(kit.cube.clone()), MeshMaterial3d(paint.clone()), Transform::from_translation(at).with_scale(size), NotShadowCaster));
            }
        }
    };
    let at = editor.cursor.as_vec3() * 0.5;
    if let Area::Second(a) = editor.area {
        let a = a.as_vec3() * 0.5;
        outline((a + at) * 0.5, ((a - at) * 0.5).abs() + Vec3::new(0.05, 2.0, 0.05), Vec3::new(1.0, 0.8, 0.2), 0.08);
    } else {
        let mut box_round = |i: Option<usize>, color, thick| {
            if let Some(f) = i.and_then(|i| editor.shapes.get(i)) {
                outline(f.mid, f.half + 0.04, color, thick);
            }
        };
        if under != editor.chosen {
            box_round(under, INK, 0.05);
        }
        box_round(editor.chosen, Vec3::new(1.0, 0.62, 0.12), 0.09);
    }
    // Which way is which: red across, green up, blue along.
    let origin = editor.chosen.and_then(|i| editor.level.pieces.get(i)).map_or(at, Piece::pos);
    if !ring && editor.chosen.is_none() {
        return;
    }
    let grip = editor.chosen.map(|_| editor.grip);
    if grip == Some(Grip::Turn) {
        let arm = kit.on_top(&mut materials, Vec3::new(0.25, 0.95, 0.15));
        commands.spawn((Frame, Mesh3d(kit.thin_torus.clone()), MeshMaterial3d(arm), Transform::from_translation(origin + Vec3::Y * 0.05).with_scale(Vec3::splat(long * 1.1)), NotShadowCaster));
        return;
    }
    for (axis, color) in [Vec3::new(1.0, 0.10, 0.12), Vec3::new(0.25, 0.95, 0.15), Vec3::new(0.12, 0.40, 1.0)].into_iter().enumerate() {
        let arm = kit.on_top(&mut materials, color);
        let mut way = Vec3::ZERO;
        way[axis] = 1.0;
        let mut size = Vec3::splat(long * 0.03);
        size[axis] = long;
        commands.spawn((Frame, Mesh3d(kit.cube.clone()), MeshMaterial3d(arm.clone()), Transform::from_translation(origin + way * long * 0.5 + Vec3::Y * 0.03).with_scale(size), NotShadowCaster));
        // (Nothing to size that way, no handle.)
        if grip == Some(Grip::Size) && sized(editor.subject(), axis).is_none() {
            continue;
        }
        let tip = if grip == Some(Grip::Size) { kit.cube.clone() } else { kit.cone.clone() };
        commands.spawn((Frame, Mesh3d(tip), MeshMaterial3d(arm), Transform::from_translation(origin + way * long * 1.08 + Vec3::Y * 0.03).with_rotation(Quat::from_rotation_arc(Vec3::Y, way)).with_scale(Vec3::new(0.12, 0.18, 0.12) * long), NotShadowCaster));
    }
    if !ring {
        return;
    }
    // A pole down from the cursor shows how high it is.
    let accent = look(editor.level.world).ui;
    let paint = kit.glow(&mut materials, accent, 4.0);
    commands.spawn((Frame, Mesh3d(kit.cube.clone()), MeshMaterial3d(paint.clone()), Transform::from_translation(at - Vec3::Y * 20.0).with_scale(Vec3::new(0.03, 40.0, 0.03)), NotShadowCaster));
    commands.spawn((Frame, Mesh3d(kit.thin_torus.clone()), MeshMaterial3d(paint), Transform::from_translation(at + Vec3::Y * 0.05).with_scale(Vec3::new(1.4, 0.5, 1.4)), NotShadowCaster));
}

/// The editor's view, up and down.
const FIELD: f32 = 0.9;

/// Puts the camera where the editor looks from.
fn look_on(mut editor: ResMut<Editor>, scene: Res<Scene>, time: Res<Time<Real>>, mut rigs: Query<(&Rig, &mut Transform, &mut Projection)>) {
    if *scene != Scene::Edit {
        return;
    }
    let ed = &mut *editor;
    let dt = time.delta_secs().min(0.1);
    let k = 1.0 - (-dt * 7.0).exp();
    if let Some((at, far)) = ed.goal {
        let k = 1.0 - (-dt * 12.0).exp();
        ed.focus += (at - ed.focus) * k;
        ed.distance += (far - ed.distance) * k;
        if ed.focus.distance(at) < 0.02 && (ed.distance - far).abs() < 0.05 {
            ed.goal = None;
        }
    } else if ed.follow {
        // Keys and sticks take the view along; the mouse never does.
        let step = ed.cursor.as_vec3() * 0.5 - ed.focus;
        ed.focus += step * k * ((step.length() - 1.0) / (ed.distance * 0.25)).clamp(0.0, 1.0);
    }
    let turn = ed.turned();
    for (_, mut at, mut lens) in &mut rigs {
        at.rotation = turn;
        at.translation = ed.focus + eye(turn, ed.distance);
        if let Projection::Perspective(lens) = &mut *lens {
            lens.fov = FIELD;
        }
    }
}

// ---- The panel ----------------------------------------------------------------------------

#[derive(Component)]
struct Panel;

/// What a click or the wheel on the panel is about.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Touch {
    /// Only in the way of the mouse.
    Panel,
    Row(usize),
    Tap(Tap),
    Dial(usize),
    Shelf(usize),
    Slot(usize),
}

/// A button on the toolbar.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tap {
    Tool(Tool),
    Do(Do),
    Order(Order),
    Grip(Grip),
    Snap,
    Chain,
    Lines,
    /// Enough of the first steps.
    Skip,
}

/// Lines of the scene list that fit.
const ROWS: usize = 19;

/// How far the docks reach in.
const TOP: f32 = 46.0;
const LOW: f32 = 164.0;
const LEFT: f32 = 196.0;
const RIGHT: f32 = 290.0;

/// A place in the inspector: which way. Changed where it stands, as it changes all the time.
#[derive(Component)]
struct Where(usize);

fn whereabouts(editor: Res<Editor>, mut texts: Query<(&Where, &mut Text)>) {
    let at = editor.chosen.and_then(|i| editor.level.pieces.get(i)).map_or(editor.cursor, |p| p.at);
    for (Where(axis), mut text) in &mut texts {
        let now = format!("{:.1}", at[*axis] as f32 * 0.5);
        if text.0 != now {
            text.0 = now;
        }
    }
}

/// Lines on the ground at the height of the cursor.
#[derive(Component)]
struct Lines(i32);

fn grid_lines(mut commands: Commands, editor: Res<Editor>, scene: Res<Scene>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut old: Query<(Entity, &Lines, &mut Transform)>) {
    let step = GRIDS[editor.grid].max(2);
    let on = *scene == Scene::Edit && editor.lines;
    let at = {
        let c = editor.cursor;
        // It moves by whole squares, so it looks nailed down.
        let snap = |v: i32| (v as f32 / (step * 4) as f32).round() * (step * 4) as f32 * 0.5;
        Transform::from_xyz(snap(c.x), c.y as f32 * 0.5 + 0.015, snap(c.z))
    };
    let mut there = false;
    for (e, had, mut place) in &mut old {
        if on && had.0 == step {
            there = true;
            if *place != at {
                *place = at;
            }
        } else {
            commands.entity(e).despawn();
        }
    }
    if !on || there {
        return;
    }
    let (mut points, mut colors) = (Vec::new(), Vec::new());
    const HALF: i32 = 24;
    let size = step as f32 * 0.5;
    for i in -HALF..=HALF {
        let strong = if i % 4 == 0 { 0.34 } else { 0.12 };
        for j in -HALF..HALF {
            for (a, b) in [((i, j), (i, j + 1)), ((j, i), (j + 1, i))] {
                for (x, z) in [a, b] {
                    let far = (Vec2::new(x as f32, z as f32).length() / HALF as f32).min(1.0);
                    points.push([x as f32 * size, 0.0, z as f32 * size]);
                    colors.push([0.75, 0.9, 1.0, strong * (1.0 - far * far)]);
                }
            }
        }
    }
    let mut mesh = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, points);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    let paint = materials.add(StandardMaterial { unlit: true, alpha_mode: AlphaMode::Blend, fog_enabled: false, ..default() });
    commands.spawn((Lines(step), Mesh3d(meshes.add(mesh)), MeshMaterial3d(paint), at, NotShadowCaster, NotShadowReceiver, NoFrustumCulling));
}

/// A dial like on a mixing desk: a ring of lights and a needle.
fn dial(to: &mut ChildSpawnerCommands, faces: &Faces, i: usize, d: &Dial, on: bool, accent: Vec3) {
    const SIZE: f32 = 43.0;
    to.spawn((
        Touch::Dial(i),
        Interaction::default(),
        Node { border_radius: BorderRadius::all(Val::Px(10.0)), width: Val::Px(84.0), height: Val::Px(73.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::top(Val::Px(2.0)), border: UiRect::all(Val::Px(2.0)), ..default() },
        BackgroundColor(if on { paint(accent, 0.20) } else { paint(INK, 0.035) }),
        BorderColor::all(if on { paint(accent, 1.0) } else { Color::NONE }),
    ))
    .with_children(|c| {
        c.spawn(Node { width: Val::Px(SIZE), height: Val::Px(SIZE), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }).with_children(|ring| {
            // From seven o'clock round to five.
            const LIGHTS: usize = 13;
            for n in 0..LIGHTS {
                let f = n as f32 / (LIGHTS - 1) as f32;
                let a = (-0.75 + 1.5 * f) * PI;
                let lit = f <= d.k + 0.001;
                let r = SIZE * 0.5 - 2.5;
                ring.spawn((
                    Node { border_radius: BorderRadius::MAX, position_type: PositionType::Absolute, width: Val::Px(4.0), height: Val::Px(4.0), left: Val::Px(SIZE * 0.5 - 2.0 + a.sin() * r), top: Val::Px(SIZE * 0.5 - 2.0 - a.cos() * r), ..default() },
                    BackgroundColor(if lit { paint(accent, 1.0) } else { paint(INK, 0.16) }),
                ));
            }
            // The paint knob wears its color.
            let face = match d.knob {
                Knob::Paint if d.k > 0.0 => Vec3::from(TINTS.iter().find(|t| t.0 == d.value).map_or([0.03; 3], |t| t.1)) * 0.8,
                _ => Vec3::splat(if on { 0.10 } else { 0.03 }),
            };
            ring.spawn((
                Node { border_radius: BorderRadius::MAX, width: Val::Px(28.0), height: Val::Px(28.0), justify_content: JustifyContent::Center, border: UiRect::all(Val::Px(2.0)), ..default() },
                BackgroundColor(paint(face, 1.0)),
                BorderColor::all(paint(INK, if on { 0.9 } else { 0.30 })),
                UiTransform::from_rotation(Rot2::radians((-0.75 + 1.5 * d.k) * PI)),
            ))
            .with_child((Node { border_radius: BorderRadius::MAX, width: Val::Px(4.0), height: Val::Px(11.0), margin: UiRect::top(Val::Px(1.0)), ..default() }, BackgroundColor(paint(if on { INK } else { accent }, 1.0))));
        });
        c.spawn(text(faces, d.value.clone(), 12.0, if on { INK } else { DIM.lerp(INK, 0.6) }, false));
        c.spawn(text(faces, d.name, 9.0, DIM.lerp(INK, 0.15), false));
    });
}

const BACK: Vec3 = Vec3::new(0.012, 0.014, 0.020);
const EDGE: Vec3 = Vec3::new(0.045, 0.052, 0.068);

/// Every dock is the same flat dark panel, edge to edge.
fn dock(node: Node) -> impl Bundle {
    (Touch::Panel, Interaction::default(), node, BackgroundColor(paint(BACK, 0.96)), BorderColor::all(paint(EDGE, 1.0)))
}

/// The title strip of a dock.
fn strip(c: &mut ChildSpawnerCommands, faces: &Faces, name: &str, right: &str) {
    c.spawn((Node { height: Val::Px(26.0), align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, padding: UiRect::horizontal(Val::Px(10.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(paint(EDGE * 0.7, 1.0)))).with_children(|r| {
        r.spawn(text(faces, name, 11.0, INK, false));
        r.spawn(text(faces, right, 11.0, DIM.lerp(INK, 0.35), false));
    });
}

fn heading(c: &mut ChildSpawnerCommands, faces: &Faces, name: &str) {
    c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(10.0), margin: UiRect::vertical(Val::Px(2.0)), ..default() }).with_children(|r| {
        r.spawn(text(faces, name, 10.0, DIM.lerp(INK, 0.3), false));
        r.spawn((Node { flex_grow: 1.0, height: Val::Px(1.0), ..default() }, BackgroundColor(paint(INK, 0.12))));
    });
}

/// A toolbar button: lit when on.
fn button(r: &mut ChildSpawnerCommands, faces: &Faces, tap: Tap, name: &str, key: &str, on: bool, accent: Vec3) {
    r.spawn((
        Touch::Tap(tap),
        Interaction::default(),
        Node { border_radius: BorderRadius::all(Val::Px(5.0)), height: Val::Px(30.0), align_items: AlignItems::Center, column_gap: Val::Px(6.0), padding: UiRect::horizontal(Val::Px(9.0)), border: UiRect::all(Val::Px(1.0)), ..default() },
        BackgroundColor(if on { paint(accent, 1.0) } else { paint(EDGE, 1.0) }),
        BorderColor::all(paint(INK, if on { 0.5 } else { 0.07 })),
    ))
    .with_children(|b| {
        b.spawn(text(faces, name, 11.5, if on { Vec3::splat(0.01) } else { INK }, false));
        if !key.is_empty() {
            b.spawn(text(faces, key, 10.0, if on { Vec3::splat(0.12) } else { DIM.lerp(INK, 0.1) }, false));
        }
    });
}

/// What a piece looks like in a list: its shelf's color.
fn swatch(kind: Kind) -> Vec3 {
    const COLORS: [Vec3; 9] = [
        Vec3::new(0.75, 0.70, 0.60), Vec3::new(0.35, 0.70, 1.0), Vec3::new(0.35, 0.95, 0.55), Vec3::new(1.0, 0.30, 0.25), Vec3::new(1.0, 0.45, 0.80),
        Vec3::new(0.30, 0.95, 1.0), Vec3::new(1.0, 0.80, 0.25), Vec3::new(1.0, 1.0, 1.0), Vec3::new(0.40, 0.75, 0.30),
    ];
    Kind::SHELVES.iter().position(|(_, kinds)| kinds.contains(&kind)).map_or(INK, |i| COLORS[i])
}

fn panel(
    mut commands: Commands,
    editor: Res<Editor>,
    scene: Res<Scene>,
    pages: Res<Pages>,
    menu: Res<Menu>,
    settings: Res<Settings>,
    faces: Res<Faces>,
    old: Query<Entity, With<Panel>>,
    overlay: Query<Entity, With<ui::Overlay>>,
    studio: Res<crate::studio::Studio>,
    profile: Res<Profile>,
    mut last: Local<String>,
) {
    let on = *scene == Scene::Edit && !pages.open();
    let step = STEPS.iter().position(|s| !profile.seen.iter().any(|d| d == s.0));
    let dials = editor.dials();
    let first = editor.subject();
    let note = if editor.note.1 > 0.0 { editor.note.0.as_str() } else { "" };
    let key = format!(
        "{on} {} {:?} {} {} {} {:?} {} {} {:?} {note} {} {:?} {:?} {:?} {} {} {:?} {step:?} {} {} {} {:?}",
        studio.hung, editor.hand.len(), editor.shelf, editor.slot, editor.knob, dials.iter().map(|d| &d.value).collect::<Vec<_>>(), editor.level.pieces.len(), editor.level.name, editor.area, editor.level.par + editor.level.world as u32, menu.device, editor.tool, editor.chosen, editor.scroll, editor.lines, first.kind, editor.more, settings.edit_guide, editor.live, editor.grip
    );
    if *last == key {
        return;
    }
    *last = key;
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(camera) = overlay.iter().next().filter(|_| on) else { return };
    let accent = look(editor.level.world).ui;
    let faces = &*faces;
    let world = editor.level.world;
    // (A full stop alone is too small to read; the same key is ">".)
    let on_key = |a: Do| match menu.prompt(&settings, a) {
        key if a == Do::Undo && key == "-" => if menu.device.is_pad() { key } else { "CTRL Z".into() },
        key if key == "." => ">".into(),
        key if key == "," => "<".into(),
        key => key,
    };
    let select = editor.tool == Tool::Select;
    let docked = |node: Node| Node { position_type: PositionType::Absolute, flex_direction: FlexDirection::Column, overflow: Overflow::clip(), ..node };
    let row = |gap| Node { align_items: AlignItems::Center, column_gap: Val::Px(gap), ..default() };
    commands.spawn((Panel, UiTargetCamera(camera), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), position_type: PositionType::Absolute, ..default() })).with_children(|page| {
        // ---- Toolbar.
        page.spawn(dock(Node { flex_direction: FlexDirection::Row, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(0.0), height: Val::Px(TOP), align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, padding: UiRect::horizontal(Val::Px(8.0)), border: UiRect::bottom(Val::Px(1.0)), ..docked(default()) })).with_children(|bar| {
            let split = |r: &mut ChildSpawnerCommands| {
                r.spawn((Node { width: Val::Px(1.0), height: Val::Px(24.0), margin: UiRect::horizontal(Val::Px(4.0)), ..default() }, BackgroundColor(paint(INK, 0.15))));
            };
            bar.spawn(row(4.0)).with_children(|r| {
                let letter = |k: &'static str| if menu.device.is_pad() { "" } else { k };
                button(r, faces, Tap::Tool(Tool::Build), "BUILD", letter("B"), !select, accent);
                split(r);
                button(r, faces, Tap::Grip(Grip::Move), "MOVE", letter("W"), select && editor.grip == Grip::Move, accent);
                button(r, faces, Tap::Grip(Grip::Turn), "TURN", letter("E"), select && editor.grip == Grip::Turn, accent);
                button(r, faces, Tap::Grip(Grip::Size), "SIZE", letter("R"), select && editor.grip == Grip::Size, accent);
                split(r);
                button(r, faces, Tap::Do(Do::Pick), "COPY", &on_key(Do::Pick), false, accent);
                button(r, faces, Tap::Do(Do::Delete), "DELETE", "", false, accent);
                split(r);
                button(r, faces, Tap::Order(Order::Undo), "UNDO", &on_key(Do::Undo), false, accent);
                button(r, faces, Tap::Order(Order::Redo), "REDO", "", false, accent);
            });
            bar.spawn(row(4.0)).with_children(|r| {
                button(r, faces, Tap::Order(Order::Test), "PLAY", if menu.device.is_pad() { "" } else { "F5" }, true, Vec3::new(0.20, 0.95, 0.40));
                button(r, faces, Tap::Order(Order::TestHere), "FROM HERE", "", false, accent);
            });
            bar.spawn(row(4.0)).with_children(|r| {
                button(r, faces, Tap::Snap, "SNAP", &format!("{:.1} M", GRIDS[editor.grid] as f32 * 0.5), false, accent);
                button(r, faces, Tap::Chain, "CHAIN", "", editor.chain, accent);
                button(r, faces, Tap::Lines, "GRID", "", editor.lines, accent);
                split(r);
                button(r, faces, Tap::Order(Order::Save), "SAVE", "", false, accent);
                button(r, faces, Tap::Do(Do::Tools), "TOOLS", &on_key(Do::Tools), false, accent);
            });
        });
        // ---- Scene: every piece there is.
        page.spawn(dock(Node { left: Val::Px(0.0), top: Val::Px(TOP), bottom: Val::Px(LOW), width: Val::Px(196.0), border: UiRect::right(Val::Px(1.0)), ..docked(default()) })).with_children(|c| {
            strip(c, faces, "SCENE", &format!("{} / {MAX_PIECES}", editor.level.pieces.len()));
            c.spawn(Node { flex_direction: FlexDirection::Column, padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)), row_gap: Val::Px(3.0), ..default() }).with_children(|h| {
                h.spawn(text(faces, editor.level.name.clone(), 16.0, INK, true));
                match editor.missing() {
                    Some(what) => h.spawn(text(faces, what, 10.0, crate::race::GOLD, false)),
                    None => h.spawn(text(faces, format!("AUTHOR TIME {}", clock(editor.level.par)), 10.0, crate::race::GOOD, false)),
                };
            });
            let count = editor.level.pieces.len();
            let from = editor.scroll.min(count.saturating_sub(ROWS));
            for (i, p) in editor.level.pieces.iter().enumerate().skip(from).take(ROWS) {
                let here = editor.chosen == Some(i);
                c.spawn((
                    Touch::Row(i),
                    Interaction::default(),
                    Node { height: Val::Px(21.0), flex_shrink: 0.0, align_items: AlignItems::Center, column_gap: Val::Px(7.0), padding: UiRect::horizontal(Val::Px(9.0)), ..default() },
                    BackgroundColor(if here { paint(accent, 1.0) } else { paint(INK, if i % 2 == 0 { 0.025 } else { 0.0 }) }),
                ))
                .with_children(|r| {
                    r.spawn((Node { border_radius: BorderRadius::all(Val::Px(2.0)), width: Val::Px(8.0), height: Val::Px(8.0), ..default() }, BackgroundColor(paint(swatch(p.kind), 1.0))));
                    r.spawn((Node { flex_grow: 1.0, ..default() }, text(faces, p.kind.title(), 11.0, if here { Vec3::splat(0.01) } else { DIM.lerp(INK, 0.65) }, false)));
                    r.spawn(text(faces, format!("{}", i + 1), 9.0, if here { Vec3::splat(0.1) } else { DIM * 0.8 }, false));
                });
            }
        });
        // ---- Inspector: the piece in hand or the one chosen.
        page.spawn(dock(Node { right: Val::Px(0.0), top: Val::Px(TOP), bottom: Val::Px(LOW), width: Val::Px(290.0), border: UiRect::left(Val::Px(1.0)), ..docked(default()) })).with_children(|c| {
            strip(c, faces, "INSPECTOR", match editor.chosen { Some(_) => "CHANGES AT ONCE", None if select => "", None => "IN HAND" });
            c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(5.0), padding: UiRect::all(Val::Px(10.0)), ..default() }).with_children(|c| {
                if select && editor.chosen.is_none() {
                    // Nothing to inspect: say how to, and what there is.
                    c.spawn(text(faces, "NOTHING CHOSEN", 18.0, INK, true));
                    c.spawn(text(faces, if menu.device.is_pad() { "MOVE THE CURSOR TO A PART AND TAKE IT" } else { "CLICK A PART, HERE OR IN THE SCENE LIST" }, 10.0, accent.lerp(INK, 0.45), false));
                    heading(c, faces, "LEVEL");
                    let count = |k: Kind| editor.level.pieces.iter().filter(|p| p.kind == k).count();
                    for (name, value) in [("WORLD", crate::campaign::WORLDS[world as usize % crate::campaign::WORLDS.len()].name.to_string()), ("PARTS", format!("{}", editor.level.pieces.len())), ("CHECKPOINTS", count(Kind::Check).to_string()), ("GEMS", count(Kind::Gem).to_string()), ("RELIC", if count(Kind::Relic) > 0 { "HIDDEN" } else { "NONE YET" }.into())] {
                        c.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|r| {
                            r.spawn(text(faces, name, 11.0, DIM.lerp(INK, 0.4), false));
                            r.spawn(text(faces, value, 11.0, INK, false));
                        });
                    }
                    return;
                }
                let many = if editor.chosen.is_some() { 1 } else { editor.hand.len() };
                c.spawn(Node { column_gap: Val::Px(10.0), align_items: AlignItems::Center, ..default() }).with_children(|top| {
                    if many == 1 && let Some(image) = studio.picture(world, first.kind) {
                        top.spawn((Node { border_radius: BorderRadius::all(Val::Px(5.0)), width: Val::Px(84.0), height: Val::Px(50.0), flex_shrink: 0.0, ..default() }, ImageNode::new(image), BackgroundColor(paint(INK, 0.06))));
                    }
                    top.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), flex_shrink: 1.0, ..default() }).with_children(|t| {
                        t.spawn(text(faces, if many > 1 { format!("{many} PIECES") } else { first.kind.title().into() }, 18.0, INK, true));
                        t.spawn(text(faces, if many > 1 { "PLACE AS OFTEN AS YOU LIKE" } else { first.kind.blurb() }, 10.0, accent.lerp(INK, 0.45), false));
                    });
                });
                let grid = || Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(5.0), row_gap: Val::Px(5.0), ..default() };
                let own = dials.iter().take_while(|d| !matches!(d.knob, Knob::Turn | Knob::Grid | Knob::Chain)).count();
                if own > 0 {
                    heading(c, faces, "SHAPE AND LOOK");
                    c.spawn(grid()).with_children(|g| {
                        for (i, d) in dials[..own].iter().enumerate() {
                            dial(g, faces, i, d, i == editor.knob, accent);
                        }
                    });
                }
                heading(c, faces, "PLACING");
                c.spawn(grid()).with_children(|g| {
                    for (i, d) in dials.iter().enumerate().skip(own) {
                        dial(g, faces, i, d, i == editor.knob, accent);
                    }
                });
                let at = if editor.chosen.is_some() { first.at } else { editor.cursor };
                c.spawn(Node { justify_content: JustifyContent::SpaceBetween, margin: UiRect::top(Val::Px(3.0)), ..default() }).with_children(|r| {
                    for (axis, (name, v, color)) in [("X", at.x, Vec3::new(1.0, 0.35, 0.35)), ("Y", at.y, Vec3::new(0.45, 1.0, 0.4)), ("Z", at.z, Vec3::new(0.4, 0.65, 1.0))].into_iter().enumerate() {
                        r.spawn((Node { border_radius: BorderRadius::all(Val::Px(4.0)), width: Val::Px(84.0), height: Val::Px(22.0), align_items: AlignItems::Center, column_gap: Val::Px(8.0), padding: UiRect::horizontal(Val::Px(7.0)), ..default() }, BackgroundColor(paint(INK, 0.05)))).with_children(|b| {
                            b.spawn(text(faces, name, 11.0, color, false));
                            b.spawn((Where(axis), text(faces, format!("{:.1}", v as f32 * 0.5), 11.0, INK, false)));
                        });
                    }
                });
            });
        });
        // ---- What is going on, over the view.
        let shout = match editor.area {
            Area::First => "MARK ONE CORNER",
            Area::Second(_) => "MARK THE OTHER CORNER",
            Area::No => note,
        };
        let window = |node: Node| Node { position_type: PositionType::Absolute, left: Val::Px(196.0), right: Val::Px(290.0), justify_content: JustifyContent::Center, ..node };
        if !shout.is_empty() {
            page.spawn(Node { top: Val::Px(TOP + if step.is_some() && settings.show_tips { 112.0 } else { 14.0 }), ..window(default()) }).with_child((text(faces, shout, 26.0, INK, true), TextShadow { offset: Vec2::splat(3.0), color: paint(Vec3::ZERO, 0.8) }));
        }
        let pad = menu.device.is_pad();
        // The first steps, one at a time, until each has been done once.
        if let Some(n) = step.filter(|_| settings.show_tips) {
            let (id, what, why) = STEPS[n];
            let say = |keys: &str, sticks: &str| if pad { sticks.to_string() } else { keys.to_string() };
            let two = |a: Do, b: Do| format!("{} {}", on_key(a), on_key(b));
            let button = match id {
                "ed-move" => say("MOUSE", "LEFT STICK"),
                "ed-look" => say("RIGHT MOUSE", "RIGHT STICK"),
                "ed-part" => two(Do::LastPiece, Do::NextPiece),
                "ed-place" => if editor.live { say("CLICK", &on_key(Do::Place)) } else { on_key(Do::Place) },
                "ed-turn" => on_key(Do::Turn),
                "ed-high" => say("SHIFT + WHEEL", &two(Do::Lower, Do::Raise)),
                "ed-knob" => say("ARROWS", "D-PAD"),
                "ed-shelf" => on_key(Do::Shelf),
                "ed-choose" => say("RIGHT CLICK, THEN CLICK IT", &on_key(Do::Grab)),
                "ed-undo" => on_key(Do::Undo),
                _ if pad => format!("HOLD {} + {}", on_key(Do::Shelf), on_key(Do::Place)),
                _ => on_key(Do::Test),
            };
            page.spawn(Node { top: Val::Px(TOP + 12.0), ..window(default()) }).with_children(|c| {
                c.spawn((Touch::Panel, Interaction::default(), Node { border_radius: BorderRadius::all(Val::Px(8.0)), width: Val::Px(500.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(7.0), padding: UiRect::axes(Val::Px(16.0), Val::Px(11.0)), border: UiRect::left(Val::Px(4.0)), ..default() }, BackgroundColor(paint(BACK, 0.92)), BorderColor::all(paint(accent, 1.0)))).with_children(|t| {
                    t.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        r.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(12.0), ..default() }).with_children(|r| {
                            cap(r, faces, &button, "");
                            r.spawn(text(faces, what, 20.0, INK, true));
                        });
                        if pad {
                            r.spawn(text(faces, format!("{} / {}", n + 1, STEPS.len()), 11.0, DIM.lerp(INK, 0.4), false));
                        } else {
                            self::button(r, faces, Tap::Skip, "SKIP", "", false, accent);
                        }
                    });
                    t.spawn(text(faces, why, 11.5, accent.lerp(INK, 0.5), false));
                    t.spawn(Node { column_gap: Val::Px(4.0), ..default() }).with_children(|r| {
                        for (i, s) in STEPS.iter().enumerate() {
                            let done = profile.seen.iter().any(|d| d == s.0);
                            r.spawn((Node { border_radius: BorderRadius::all(Val::Px(2.0)), flex_grow: 1.0, height: Val::Px(4.0), ..default() }, BackgroundColor(if done { paint(crate::race::GOOD, 1.0) } else if i == n { paint(accent, 1.0) } else { paint(INK, 0.18) })));
                        }
                    });
                });
            });
        }
        // Every button of the pad, and what it does right now.
        if pad && (settings.edit_guide == 2 || editor.more) {
            let two = |a: Do, b: Do| format!("{} {}", on_key(a), on_key(b));
            let chosen = editor.chosen.is_some();
            let more = on_key(Do::Shelf);
            let list: Vec<(String, &str)> = if editor.more {
                vec![
                    (on_key(Do::Place), "PLAY THE LEVEL"),
                    (on_key(Do::Grab), if select { "BUILD AGAIN" } else { "SELECT PARTS" }),
                    (on_key(Do::Turn), "GRID SIZE"),
                    (on_key(Do::Delete), "CHAIN ON OR OFF"),
                    (two(Do::LastPiece, Do::NextPiece), "OTHER SHELF"),
                    ("RIGHT STICK".into(), "NEARER, FURTHER"),
                    (on_key(Do::Undo), "REDO"),
                ]
            } else {
                vec![
                    ("LEFT STICK".into(), if chosen { "MOVE IT" } else { "MOVE THE CURSOR" }),
                    ("RIGHT STICK".into(), "LOOK AROUND"),
                    (two(Do::Lower, Do::Raise), "LOWER, HIGHER"),
                    (on_key(Do::Place), if chosen { "LET GO" } else if select { "CHOOSE" } else if !editor.lifted.is_empty() { "PUT DOWN" } else { "PLACE" }),
                    (on_key(Do::Grab), if chosen { "PICK IT UP" } else { "CHOOSE A PLACED PART" }),
                    (on_key(Do::Turn), "TURN"),
                    (on_key(Do::Delete), "DELETE"),
                    (two(Do::LastPiece, Do::NextPiece), if select { "NEXT IN THE SCENE" } else { "OTHER PART" }),
                    ("D-PAD".into(), "KNOBS"),
                    (on_key(Do::Pick), "COPY A PLACED PART"),
                    (on_key(Do::Undo), "UNDO"),
                    (more.clone(), "NEXT SHELF"),
                    (format!("HOLD {more}"), "MORE BUTTONS"),
                    (on_key(Do::Tools), if select || !editor.lifted.is_empty() { "BACK" } else { "MENU" }),
                ]
            };
            page.spawn((
                Node { border_radius: BorderRadius::all(Val::Px(7.0)), position_type: PositionType::Absolute, left: Val::Px(204.0), bottom: Val::Px(LOW + 8.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), padding: UiRect::all(Val::Px(9.0)), ..default() },
                BackgroundColor(paint(BACK, 0.80)),
            ))
            .with_children(|c| {
                c.spawn(text(faces, if editor.more { format!("WHILE YOU HOLD {more}") } else { "BUTTONS".into() }, 11.0, accent.lerp(INK, 0.3), false));
                for (key, what) in list {
                    c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), height: Val::Px(21.0), ..default() }).with_children(|r| {
                        r.spawn((Node { border_radius: BorderRadius::all(Val::Px(4.0)), width: Val::Px(84.0), height: Val::Px(19.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }, BackgroundColor(paint(INK, 0.92)))).with_child(text(faces, key, 10.5, Vec3::splat(0.01), false));
                        r.spawn(text(faces, what, 11.0, INK, false));
                    });
                }
                if !editor.more {
                    c.spawn(text(faces, "HIDE THIS IN THE MENU", 9.0, DIM.lerp(INK, 0.2), false));
                }
            });
        }
        page.spawn(Node { bottom: Val::Px(LOW + 8.0), ..window(default()) }).with_children(|c| {
            if settings.edit_guide == 0 || pad && (settings.edit_guide == 2 || editor.more) {
                return;
            }
            c.spawn((Node { border_radius: BorderRadius::all(Val::Px(7.0)), column_gap: Val::Px(12.0), padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)), ..default() }, BackgroundColor(paint(BACK, 0.72)))).with_children(|r| {
                let knobs = if menu.device.is_pad() { "D-PAD" } else { "ARROWS" };
                let two = |a: Do, b: Do| format!("{} {}", on_key(a), on_key(b));
                let hints: Vec<(String, &str)> = if !editor.lifted.is_empty() {
                    vec![(on_key(Do::Place), "PUT DOWN"), (on_key(Do::Turn), "TURN"), (on_key(Do::Tools), "PUT BACK")]
                } else if editor.chosen.is_some() {
                    if pad {
                        vec![("LEFT STICK".into(), "MOVE IT"), (knobs.into(), "KNOBS"), (on_key(Do::Place), "LET GO"), (on_key(Do::Turn), "TURN"), (on_key(Do::Delete), "DELETE"), (on_key(Do::Tools), "DONE")]
                    } else {
                        vec![("W E R".into(), "MOVE, TURN, SIZE"), ("CTRL D".into(), "ANOTHER"), (on_key(Do::Focus), "LOOK AT IT"), (on_key(Do::Delete), "DELETE")]
                    }
                } else if select {
                    vec![(if menu.device.is_pad() { on_key(Do::Place) } else { "CLICK".into() }, "CHOOSE A PART"), (on_key(Do::NextPiece), "NEXT IN LIST"), if pad { (on_key(Do::Tools), "BUILD AGAIN") } else { ("B".into(), "BUILD AGAIN") }]
                } else {
                    vec![(if editor.live && !pad { "CLICK".into() } else { on_key(Do::Place) }, "PLACE"), (on_key(Do::Turn), "TURN"), (knobs.into(), "KNOBS"), (if pad { two(Do::Lower, Do::Raise) } else { "SHIFT WHEEL".into() }, "HEIGHT"), if pad { (on_key(Do::Grab), "CHOOSE PLACED") } else { ("RIGHT CLICK".into(), "CHOOSE PLACED") }]
                };
                for (key, what) in hints {
                    cap(r, faces, &key, what);
                }
            });
        });
        // ---- Parts.
        page.spawn(dock(Node { left: Val::Px(0.0), right: Val::Px(0.0), bottom: Val::Px(0.0), height: Val::Px(LOW), border: UiRect::top(Val::Px(1.0)), ..docked(default()) })).with_children(|c| {
            c.spawn((Node { height: Val::Px(32.0), column_gap: Val::Px(2.0), align_items: AlignItems::FlexEnd, padding: UiRect::left(Val::Px(8.0)), ..default() }, BackgroundColor(paint(EDGE * 0.7, 1.0)))).with_children(|r| {
                for (i, (name, kinds)) in Kind::SHELVES.iter().enumerate() {
                    let here = i == editor.shelf;
                    r.spawn((
                        Touch::Shelf(i),
                        Interaction::default(),
                        Node { width: Val::Px(116.0), height: Val::Px(28.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, column_gap: Val::Px(7.0), border: UiRect::top(Val::Px(2.0)), ..default() },
                        BackgroundColor(if here { paint(BACK, 1.0) } else { Color::NONE }),
                        BorderColor::all(if here { paint(accent, 1.0) } else { Color::NONE }),
                    ))
                    .with_children(|t| {
                        t.spawn((Node { border_radius: BorderRadius::all(Val::Px(2.0)), width: Val::Px(8.0), height: Val::Px(8.0), ..default() }, BackgroundColor(paint(swatch(kinds[0]), 1.0))));
                        t.spawn(text(faces, *name, 11.5, if here { INK } else { DIM.lerp(INK, 0.4) }, false));
                    });
                }
                r.spawn(Node { height: Val::Px(28.0), align_items: AlignItems::Center, column_gap: Val::Px(10.0), margin: UiRect::left(Val::Px(12.0)), ..default() }).with_children(|k| {
                    cap(k, faces, &on_key(Do::Shelf), "SHELF");
                });
            });
            c.spawn(Node { flex_grow: 1.0, padding: UiRect::horizontal(Val::Px(8.0)), ..row(6.0) }).with_children(|r| {
                for (i, kind) in Kind::SHELVES[editor.shelf].1.iter().enumerate() {
                    let here = i == editor.slot && !select;
                    r.spawn((
                        Touch::Slot(i),
                        Interaction::default(),
                        Node { border_radius: BorderRadius::all(Val::Px(6.0)), width: Val::Px(120.0), height: Val::Px(112.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, padding: UiRect { top: Val::Px(5.0), bottom: Val::Px(7.0), ..default() }, border: UiRect::all(Val::Px(2.0)), ..default() },
                        BackgroundColor(if here { paint(accent, 0.24) } else { paint(EDGE, 0.8) }),
                        BorderColor::all(if here { paint(accent, 1.0) } else { Color::NONE }),
                    ))
                    .with_children(|card| {
                        let mut shot = card.spawn(Node { width: Val::Px(112.0), height: Val::Px(67.0), ..default() });
                        if let Some(image) = studio.picture(world, *kind) {
                            shot.insert(ImageNode::new(image).with_color(Color::WHITE.with_alpha(if here { 1.0 } else { 0.88 })));
                        }
                        card.spawn(text(faces, kind.title(), 10.5, if here { INK } else { DIM.lerp(INK, 0.65) }, false));
                    });
                }
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::Course;

    #[test]
    fn chains_join_up_and_undo_goes_all_the_way_back() {
        let mut ed = Editor::default();
        ed.open("t".into(), Level::default());
        let before = ed.level.pieces.clone();
        for (shelf, slot) in [(0, 1), (1, 0), (0, 0), (1, 1), (0, 4)] {
            ed.take(shelf, slot);
            ed.joined = true;
            ed.place().unwrap();
        }
        assert_eq!(ed.level.pieces.len(), before.len() + 5);
        // Each one's near end lies on the far end of the one before.
        let laid = &ed.level.pieces[before.len()..];
        for pair in laid.windows(2) {
            let (end, rot) = geometry::exit(&pair[0]);
            let near = pair[1].at - spin(IVec3::new(0, 0, -reach(&pair[1])), pair[1].rot);
            assert_eq!((end, rot), (near, pair[1].rot));
        }
        while ed.step_back(false) {}
        assert_eq!(ed.level.pieces, before);
        while ed.step_back(true) {}
        assert_eq!(ed.level.pieces.len(), before.len() + 5);
    }

    #[test]
    fn every_knob_of_every_piece_turns_and_stays_in_range() {
        let mut ed = Editor::default();
        for (shelf, (_, kinds)) in Kind::SHELVES.iter().enumerate() {
            for slot in 0..kinds.len() {
                ed.take(shelf, slot);
                for knob in 0..ed.dials().len() {
                    ed.knob = knob;
                    for by in [1, 1, -1, -1, -1] {
                        ed.twist(by, true);
                        let d = &ed.dials()[knob];
                        assert!((0.0..=1.0).contains(&d.k), "{} {}", d.name, d.k);
                    }
                }
                Course::new(&Level { pieces: ed.placed(), ..default() });
            }
        }
    }

    #[test]
    fn the_mouse_meets_what_is_there_and_nothing_else() {
        let mut ed = Editor::default();
        ed.level.pieces = vec![piece(Kind::Box, [0, 0, 0], 0, Skin::Track, &[8, 1, 8]), piece(Kind::Bend, [40, 0, 0], 0, Skin::Track, &[24, 10, 0, 0, 0])];
        ed.measure();
        let down = |x: f32, z: f32| ed.aimed(Vec3::new(x, 50.0, z), Vec3::new(1e-6, -1.0, 1e-6).normalize());
        assert_eq!(down(0.0, 0.0).first().map(|m| m.0), Some(0));
        assert!(down(6.0, 0.0).is_empty());
        // The bend's own floor counts, the empty corner of the box round it does not.
        let f = &ed.shapes[1];
        let hits = (0..400).filter(|i| !down(f.mid.x + f.half.x * ((i % 20) as f32 / 10.0 - 0.95), f.mid.z + f.half.z * ((i / 20) as f32 / 10.0 - 0.95)).is_empty()).count();
        assert!((40..340).contains(&hits), "{hits}");
        // Straight at an arrow: as far along it as the ray passes.
        let far = along_line(Vec3::ZERO, Vec3::Y, Vec3::new(10.0, 3.0, 0.0), Vec3::NEG_X).unwrap();
        assert!((far - 3.0).abs() < 1e-4, "{far}");
    }

    #[test]
    fn a_piece_clicks_on_to_a_free_end_near_the_mouse() {
        let mut ed = Editor::default();
        ed.level.pieces = vec![piece(Kind::Box, [0, 0, 0], 0, Skin::Track, &[8, 1, 8])];
        ed.measure();
        let mouse = |x: f32, z: f32| move |y: f32| Some(Vec3::new(x, y, z));
        assert_eq!(ed.magnet(mouse(1.5, -3.0)), Some((IVec3::new(0, 0, -4), 0)));
        assert_eq!(ed.magnet(mouse(9.0, 0.0)), None);
        // Taken by another piece, or with chaining off: left alone.
        ed.chain = false;
        assert_eq!(ed.magnet(mouse(1.5, -3.0)), None);
        ed.chain = true;
        ed.level.pieces.push(piece(Kind::Box, [0, 0, -8], 0, Skin::Track, &[8, 1, 8]));
        ed.measure();
        assert_eq!(ed.magnet(mouse(0.0, -6.5)), Some((IVec3::new(0, 0, -12), 0)));
    }

    #[test]
    fn mirroring_twice_changes_nothing() {
        for i in 0..STAMPS.len() {
            for p in stamp(i) {
                assert_eq!(mirrored(mirrored(p)), p);
            }
        }
    }
}
