//! Building one level with several people. The host's copy counts: everyone sends what they
//! changed, the host puts it in and tells everyone, and all make the same changes in the same
//! order. What we did ourselves shows at once and is put on top until the host has said it back.

use crate::{
    editor::{Edit, Editor},
    face::Faces,
    geometry,
    level::{Kind, Laws, Level, MAX_PIECES, Piece, Skin},
    marbles::DESIGNS,
    menus::Pages,
    online::{Club, Down, Up},
    race::{Rig, Scene},
    save,
    sound::{Fx, Speaker},
    stage::Kit,
};
use bevy::{light::NotShadowCaster, prelude::*};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A piece as it goes over the wire.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Bit([i32; 3], [u8; 4], [i16; crate::level::MAX_PARAMS]);

impl From<Piece> for Bit {
    fn from(p: Piece) -> Self {
        Self(p.at.into(), [p.kind as u8, p.skin as u8, p.tint, p.rot], p.p)
    }
}

impl Bit {
    /// Nothing, if it is of a kind we do not know.
    fn piece(self) -> Option<Piece> {
        let [kind, skin, tint, rot] = self.1;
        Some(Piece { skin: *Skin::ALL.get(skin as usize)?, tint, rot, p: self.2, ..Piece::new(*Kind::ALL.get(kind as usize)?, self.0.into()) }.sane())
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Change {
    Add(Bit),
    Remove(Bit),
    /// Moved, turned, painted: it was that and is this.
    Swap(Bit, Bit),
    World(u8),
    Laws([i16; 4]),
    Name(String),
    Hint(String),
}

impl Change {
    /// Where a piece is after this.
    pub fn follow(&self, p: Piece) -> Piece {
        match self {
            Change::Swap(was, now) if was.piece() == Some(p) => now.piece().unwrap_or(p),
            _ => p,
        }
    }

    /// Changes pieces alone; the rest is for [`apply`]. What someone else took away meanwhile stays away.
    pub fn pieces(&self, all: &mut Vec<Piece>) {
        // There is one start and one relic.
        let alone = |all: &mut Vec<Piece>, p: &Piece| {
            if matches!(p.kind, Kind::Start | Kind::Relic) {
                all.retain(|q| q.kind != p.kind || q == p);
            }
        };
        match self {
            Change::Add(bit) => {
                if let Some(p) = bit.piece().filter(|p| !all.contains(p)) {
                    alone(all, &p);
                    if all.len() < MAX_PIECES {
                        all.push(p);
                    }
                }
            }
            Change::Remove(bit) => {
                if let Some(i) = bit.piece().and_then(|p| all.iter().position(|q| *q == p)) {
                    all.remove(i);
                }
            }
            Change::Swap(was, now) => {
                if let (Some(was), Some(now)) = (was.piece(), now.piece())
                    && let Some(i) = all.iter().position(|q| *q == was)
                {
                    if all.contains(&now) {
                        all.remove(i);
                    } else {
                        all[i] = now;
                        alone(all, &now);
                    }
                }
            }
            _ => {}
        }
    }
}

pub fn apply(level: &mut Level, changes: &[Change]) {
    for c in changes {
        match c {
            Change::World(w) => level.world = w % 5,
            Change::Laws(laws) => laws.iter().enumerate().for_each(|(i, v)| level.laws.set(i, *v)),
            Change::Name(name) => level.name = crate::level::clean(name, 28),
            Change::Hint(hint) => level.hint = crate::level::clean(hint, 90),
            _ => {
                c.pieces(&mut level.pieces);
                level.par = 0;
            }
        }
    }
}

fn laws(l: &Laws) -> [i16; 4] {
    std::array::from_fn(|i| l.get(i))
}

/// What has to be done to `from` to get `to`. (The order of the pieces does not count.)
pub fn diff(from: &Level, to: &Level) -> Vec<Change> {
    let mut out = Vec::new();
    if from.pieces != to.pieces {
        let mut left: HashMap<&Piece, i32> = HashMap::new();
        to.pieces.iter().for_each(|p| *left.entry(p).or_default() += 1);
        let mut gone = Vec::new();
        for p in &from.pieces {
            match left.get_mut(p).filter(|n| **n > 0) {
                Some(n) => *n -= 1,
                None => gone.push(*p),
            }
        }
        let mut new = Vec::new();
        for p in &to.pieces {
            if let Some(n) = left.get_mut(p).filter(|n| **n > 0) {
                *n -= 1;
                new.push(*p);
            }
        }
        if gone.len() == new.len() && gone.iter().zip(&new).all(|(a, b)| a.kind == b.kind) {
            out.extend(gone.into_iter().zip(new).map(|(a, b)| Change::Swap(a.into(), b.into())));
        } else {
            out.extend(gone.into_iter().map(|p| Change::Remove(p.into())));
            out.extend(new.into_iter().map(|p| Change::Add(p.into())));
        }
    }
    if from.world != to.world {
        out.push(Change::World(to.world));
    }
    if from.laws != to.laws {
        out.push(Change::Laws(laws(&to.laws)));
    }
    if from.name != to.name {
        out.push(Change::Name(to.name.clone()));
    }
    if from.hint != to.hint {
        out.push(Change::Hint(to.hint.clone()));
    }
    out
}

/// What someone is about to place, and where.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Hand {
    pub at: [f32; 3],
    pub holds: Option<Bit>,
}

/// Our side of it.
#[derive(Resource, Default)]
pub struct Together {
    on: bool,
    /// The level as the host has it.
    agreed: Level,
    /// Sent, and not yet said back.
    pending: Vec<Vec<Change>>,
    /// The level when we last looked for changes.
    seen: Level,
    hands: Vec<(u32, Hand)>,
    quiet: f32,
    waved: f32,
    last: Option<Hand>,
}

impl Together {
    /// Sends what changed here since last time.
    fn send(&mut self, club: &Club, level: &Level) {
        let changes = diff(&self.seen, level);
        if !changes.is_empty() {
            club.tell(Up::Edit(changes.clone()));
            self.pending.push(changes);
            self.seen = level.clone();
        }
    }

    /// The level as it is here: what is agreed, and what is on its way.
    fn whole(&self) -> Level {
        let mut level = self.agreed.clone();
        self.pending.iter().for_each(|c| apply(&mut level, c));
        level
    }
}

/// Keeps the level in the editor and the one in the room the same.
pub fn sync(mut club: ResMut<Club>, mut us: ResMut<Together>, mut editor: ResMut<Editor>, mut open: MessageWriter<Edit>, scene: Res<Scene>, time: Res<Time<Real>>, mut speaker: ResMut<Speaker>, mut said: Local<Option<u32>>) {
    if !club.building {
        if us.on {
            *us = Together::default();
        }
        club.mail.clear();
        return;
    }
    let us = &mut *us;
    if !club.on() {
        // The room is gone; the level is not.
        club.building = false;
        editor.say("THE ROOM IS GONE. THIS COPY IS YOURS");
        return;
    }
    if us.on {
        us.quiet += time.delta_secs();
        // (While a knob is being turned, a few times a second is enough.)
        if us.quiet > 0.1 || !club.mail.is_empty() {
            us.quiet = 0.0;
            us.send(&club, &editor.level);
        }
    }
    let mut foreign = Vec::new();
    let mut news = false;
    let me = club.me;
    for down in std::mem::take(&mut club.mail) {
        match down {
            Down::Site(bytes) => {
                let Some(level) = Level::from_bytes_even_empty(&bytes) else { continue };
                us.agreed = level.clone();
                if us.on {
                    // Back after the line broke: what was not heard is said again.
                    us.pending.iter().for_each(|c| club.tell(Up::Edit(c.clone())));
                    news = true;
                    continue;
                }
                *us = Together { on: true, agreed: level.clone(), seen: level.clone(), ..default() };
                let id = club.room.site.as_ref().map_or(0, |s| s.0);
                let file = club.site_file.as_ref().filter(|f| f.0 == id || f.0 == 0).map_or_else(save::new_file, |f| f.1.clone());
                club.site_file = Some((id, file.clone()));
                open.write(Edit { file, level });
                // (The editor has it with the next frame.)
                return;
            }
            Down::Edit { from, changes } if us.on => {
                apply(&mut us.agreed, &changes);
                if from == me {
                    if !us.pending.is_empty() {
                        us.pending.remove(0);
                    }
                } else {
                    foreign.extend(changes);
                }
                news = true;
            }
            Down::Hands(hands) => us.hands = hands.into_iter().filter(|h| h.0 != me && h.1.at.iter().all(|v| v.is_finite())).collect(),
            _ => {}
        }
    }
    if news {
        let whole = us.whole();
        if !foreign.is_empty() || editor.level.pieces != whole.pieces || !diff(&editor.level, &whole).is_empty() {
            let author = editor.level.author.clone();
            editor.merge(Level { author, ..whole }, &foreign);
            if !foreign.is_empty() && *scene == Scene::Edit {
                speaker.play_as(Fx::Move, 0.5, 1.2);
            }
        }
        us.seen = editor.level.clone();
    }
    if !us.on {
        return;
    }
    // What is said in the room is read here too.
    if said.is_some_and(|s| club.room.said > s) && let Some(line) = club.room.talk.last() {
        editor.say(line.clone());
    }
    *said = Some(club.room.said);
    us.waved += time.delta_secs();
    let hand = editor.pointing();
    if us.waved > 0.12 && (us.last != Some(hand) || us.waved > 1.0) && *scene == Scene::Edit {
        us.waved = 0.0;
        us.last = Some(hand);
        club.tell(Up::Hand(hand));
    }
}

/// Somebody else in the level: a light where their cursor is, or the outline of what they hold.
#[derive(Component)]
pub struct Helper(u32, bool);

#[derive(Component)]
pub struct HelperName(u32);

#[allow(clippy::too_many_arguments)]
pub fn helpers(
    mut commands: Commands,
    (us, club, scene, pages): (Res<Together>, Res<Club>, Res<Scene>, Res<Pages>),
    mut kit: ResMut<Kit>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    time: Res<Time>,
    faces: Res<Faces>,
    mut lights: Query<(Entity, &Helper, &mut Transform), Without<Rig>>,
    mut names: Query<(Entity, &HelperName, &mut Node, &mut Visibility)>,
    eyes: Query<(&Camera, &Transform), With<Rig>>,
    overlay: Query<Entity, With<crate::ui::Overlay>>,
) {
    let there = |id: u32| *scene == Scene::Edit && us.on && us.hands.iter().any(|h| h.0 == id) && club.room.members.iter().any(|m| m.id == id && m.building);
    for (e, h, _) in &lights {
        if !there(h.0) {
            commands.entity(e).despawn();
        }
    }
    for (e, n, ..) in &names {
        if !there(n.0) {
            commands.entity(e).despawn();
        }
    }
    let k = 1.0 - (-14.0 * time.delta_secs()).exp();
    for (id, hand) in us.hands.iter().filter(|h| there(h.0)) {
        let Some(m) = club.room.members.iter().find(|m| m.id == *id) else { continue };
        let color = DESIGNS[m.design as usize % DESIGNS.len()].color;
        let at = Vec3::from(hand.at);
        let (centre, half) = hand.holds.and_then(Bit::piece).map_or((at, Vec3::splat(0.001)), |p| geometry::bounds(&p));
        for (outline, want) in [(false, Transform::from_translation(at + Vec3::Y * 0.3).with_scale(Vec3::splat(0.45))), (true, Transform::from_translation(centre).with_scale(half * 2.0 + 0.1))] {
            if let Some((_, _, mut now)) = lights.iter_mut().find(|l| l.1.0 == *id && l.1.1 == outline) {
                now.translation = now.translation.lerp(want.translation, k);
                now.scale = now.scale.lerp(want.scale, k);
                continue;
            }
            let (mesh, material) = if outline { (kit.cube.clone(), kit.veil(&mut materials, color, 0.25)) } else { (kit.ball.clone(), kit.glow(&mut materials, color, 3.0)) };
            commands.spawn((Helper(*id, outline), Mesh3d(mesh), MeshMaterial3d(material), want, NotShadowCaster));
        }
        let (Ok((camera, eye)), Ok(overlay)) = (eyes.single(), overlay.single()) else { continue };
        let Some((_, _, mut node, mut seen)) = names.iter_mut().find(|n| n.1.0 == *id) else {
            commands
                .spawn((HelperName(*id), UiTargetCamera(overlay), GlobalZIndex(-11), Visibility::Hidden, Node { position_type: PositionType::Absolute, width: Val::Px(240.0), margin: UiRect::left(Val::Px(-120.0)), justify_content: JustifyContent::Center, ..default() }))
                .with_children(|c| {
                    c.spawn((Node { border_radius: BorderRadius::all(Val::Px(5.0)), padding: UiRect::axes(Val::Px(8.0), Val::Px(1.0)), ..default() }, BackgroundColor(Color::BLACK.with_alpha(0.55))))
                        .with_child(crate::ui::text(&faces, m.name.clone(), 15.0, color.lerp(Vec3::ONE, 0.55), false));
                });
            continue;
        };
        let spot = camera.world_to_ndc(&GlobalTransform::from(*eye), at + Vec3::Y * 1.1).filter(|n| n.z > 0.0 && n.z < 1.0 && n.x.abs() < 1.0 && n.y.abs() < 1.0);
        seen.set_if_neq(if spot.is_some() && !pages.open() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(n) = spot {
            node.left = Val::Percent((n.x + 1.0) * 50.0);
            node.top = Val::Percent((1.0 - n.y) * 50.0 - 3.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A few people doing things at random to one level, with everything late by a different amount:
    /// in the end all have the same.
    #[test]
    fn everyone_ends_up_with_the_same_level() {
        for seed in 0..20u32 {
            let mut dice = seed * 7919 + 1;
            let mut roll = |n: usize| {
                dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (dice >> 8) as usize % n
            };
            let first = crate::campaign::all()[seed as usize % 9].level.clone();
            let mut host = first.clone();
            let mut people: Vec<(Together, Level)> = (0..3).map(|_| (Together { on: true, agreed: first.clone(), seen: first.clone(), ..default() }, first.clone())).collect();
            let mut up: Vec<Vec<Vec<Change>>> = vec![Vec::new(); 3];
            let mut down: Vec<Vec<(usize, Vec<Change>)>> = vec![Vec::new(); 3];
            for step in 0..400 {
                let who = roll(3);
                if step < 300 {
                    let level = &mut people[who].1;
                    let i = roll(level.pieces.len().max(1));
                    match roll(6) {
                        0 if level.pieces.len() > 5 => drop(level.pieces.remove(i)),
                        1 | 2 => level.pieces.push(Piece::new(Kind::ALL[roll(Kind::ALL.len())], IVec3::new(roll(60) as i32, roll(9) as i32, -(roll(60) as i32)))),
                        3 => level.world = roll(5) as u8,
                        _ => level.pieces[i].at.x += 1 + roll(3) as i32,
                    }
                    let (us, level) = &mut people[who];
                    let changes = diff(&us.seen, level);
                    if !changes.is_empty() {
                        us.pending.push(changes.clone());
                        us.seen = level.clone();
                        up[who].push(changes);
                    }
                }
                let from = roll(3);
                if !up[from].is_empty() {
                    let changes = up[from].remove(0);
                    apply(&mut host, &changes);
                    down.iter_mut().for_each(|d| d.push((from, changes.clone())));
                }
                let to = roll(3);
                for (to, _) in (0..3).zip(0..).filter(|(t, _)| *t == to || step > 330) {
                    while !down[to].is_empty() {
                        let (from, changes) = down[to].remove(0);
                        let us = &mut people[to].0;
                        apply(&mut us.agreed, &changes);
                        if from == to {
                            us.pending.remove(0);
                        }
                        let whole = us.whole();
                        us.seen = whole.clone();
                        people[to].1 = whole;
                    }
                }
            }
            assert!(up.iter().all(Vec::is_empty));
            for (us, level) in &people {
                assert!(us.pending.is_empty());
                assert_eq!((&level.pieces, level.world), (&host.pieces, host.world), "seed {seed}");
            }
        }
    }

    #[test]
    fn undo_takes_back_only_what_was_done_here() {
        let mut ed = Editor::default();
        ed.open("x".into(), Level { pieces: vec![Piece::new(Kind::Box, IVec3::ZERO)], ..default() });
        let at = |x: i32| Piece::new(Kind::Ramp, IVec3::new(x, 0, 0));
        ed.mark();
        ed.level.pieces.push(at(10));
        // A friend adds one and moves the first.
        let theirs = [Change::Add(at(20).into()), Change::Swap(Piece::new(Kind::Box, IVec3::ZERO).into(), Piece::new(Kind::Box, IVec3::Y).into())];
        let mut level = ed.level.clone();
        apply(&mut level, &theirs);
        ed.merge(level, &theirs);
        assert_eq!(ed.level.pieces.len(), 3);
        ed.back();
        assert_eq!(ed.level.pieces, [Piece::new(Kind::Box, IVec3::Y), at(20)]);
    }

    #[test]
    fn nonsense_from_the_wire_does_no_harm() {
        let mut level = Level { pieces: vec![Piece::new(Kind::Box, IVec3::ZERO)], ..default() };
        let bad = Bit([i32::MAX, i32::MIN, 0], [250, 99, 99, 99], [i16::MAX; crate::level::MAX_PARAMS]);
        let odd = Bit([i32::MAX, i32::MIN, 0], [0, 0, 99, 99], [i16::MAX; crate::level::MAX_PARAMS]);
        apply(&mut level, &[Change::Add(bad), Change::Remove(odd), Change::Swap(odd, bad), Change::Add(odd), Change::World(200), Change::Laws([9999; 4]), Change::Name("\n\n".repeat(900))]);
        assert_eq!(level.pieces.len(), 2);
        assert_eq!(Level::from_bytes(&level.to_bytes()).map(|l| l.pieces), Some(level.pieces));
    }
}
