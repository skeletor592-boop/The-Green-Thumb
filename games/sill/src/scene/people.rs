//! The other people in the house: walking, reaching, and what they have in their hands.

use super::{InHand, Kit, mesh, tools};
use crate::{folk::{self, Piece}, game::Game, play::{Pours, Tool}, shape::Shape};
use bevy::{platform::collections::HashMap, prelude::*};
use std::f32::consts::{PI, TAU};

/// Somebody else in the house, as they are drawn: a little behind what is heard of them, so that
/// they walk and do not hop.
pub struct Figure {
    root: Entity,
    feet: Vec3,
    yaw: f32,
    pitch: f32,
    low: f32,
    /// How fast they go, and how far along in their stride.
    pace: f32,
    stride: f32,
}

impl Figure {
    fn ahead(&self) -> Vec3 {
        Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos())
    }

    /// Where they hold what they carry.
    pub fn before(&self) -> Vec3 {
        self.feet + self.ahead() * 0.42 + Vec3::Y * (0.92 - 0.4 * self.low)
    }
}

/// By their seats.
#[derive(Resource, Default)]
pub struct Folk(pub HashMap<u8, Figure>);

#[derive(Component)]
pub struct PieceOf(u8, Piece);

/// A tool in somebody's hand.
#[derive(Component)]
pub struct TheirTool(u8, Tool);

/// The others, walking about.
pub fn people(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    kit: Res<Kit>,
    mut folk: ResMut<Folk>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut places: Query<&mut Transform, Without<PieceOf>>,
    mut pieces: Query<(&PieceOf, &mut Transform)>,
    mut in_hand: Query<(&TheirTool, &mut Visibility)>,
) {
    let others = &game.play.others;
    folk.0.retain(|seat, f| {
        let there = others.iter().any(|o| o.seat == *seat);
        if !there {
            commands.entity(f.root).despawn();
        }
        there
    });
    let dt = time.delta_secs();
    let soon = 1.0 - (-11.0 * dt).exp();
    for o in others {
        let b = &o.body;
        let f = folk.0.entry(o.seat).or_insert_with(|| {
            let root = commands.spawn((Transform::from_translation(b.feet), Visibility::Inherited)).id();
            // Clothes and skin take the light as walls do, a little under the open sky's.
            let shade = |shape: &mut Shape| shape.lit(|_, _| Vec3::splat(0.72));
            let mut hand = None;
            for which in Piece::ALL {
                let part = commands.spawn((PieceOf(o.seat, which), Transform::from_translation(which.at()), Visibility::Inherited, ChildOf(root))).id();
                for (look, mut shape) in folk::piece(which, o.seat) {
                    shade(&mut shape);
                    commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.looks[&look].clone()), Transform::default(), ChildOf(part)));
                }
                if which == Piece::ArmRight {
                    hand = Some(part);
                }
            }
            for (InHand(tool, kind), pile) in tools() {
                // One packet of seeds is as good as another from afar.
                let Some(hand) = hand.filter(|_| kind == 0) else { continue };
                let held = commands.spawn((TheirTool(o.seat, tool), Transform::from_translation(folk::HAND + Vec3::new(0.0, -0.09, -0.05)).with_rotation(Quat::from_rotation_x(-0.6)), Visibility::Hidden, ChildOf(hand))).id();
                for (look, mut shape) in pile {
                    shade(&mut shape);
                    commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.looks[&look].clone()), Transform::default(), ChildOf(held)));
                }
            }
            Figure { root, feet: b.feet, yaw: b.yaw, pitch: b.pitch, low: 0.0, pace: 0.0, stride: 0.0 }
        });
        // Out of reach of a walk, they are simply there.
        const LEAP: f32 = 2.5;
        let was = f.feet;
        f.feet = if was.distance(b.feet) > LEAP { b.feet } else { was + (b.feet - was) * soon };
        // The short way round.
        f.yaw += ((b.yaw - f.yaw + PI).rem_euclid(TAU) - PI) * soon;
        f.pitch += (b.pitch - f.pitch) * soon;
        f.low += (b.crouched as u8 as f32 - f.low) * soon;
        let pace = if dt > 0.0 { (was.distance(f.feet) / dt).min(4.0) } else { 0.0 };
        f.pace += (pace - f.pace) * soon;
        f.stride += f.pace * dt * 5.2;
        if let Ok(mut at) = places.get_mut(f.root) {
            *at = Transform::from_translation(f.feet).with_rotation(Quat::from_rotation_y(f.yaw));
        }
    }
    for (PieceOf(seat, which), mut at) in &mut pieces {
        let (Some(f), Some(o)) = (folk.0.get(seat), others.iter().find(|o| o.seat == *seat)) else { continue };
        // Down on the haunches: hips lower, knees out before, the back bent.
        let (swing, step, low) = (f.stride.sin(), (f.pace / 2.0).min(1.0), f.low);
        let mut place = which.at();
        let turn = match which {
            Piece::LegLeft => swing * 0.55 * step,
            Piece::LegRight => -swing * 0.55 * step,
            Piece::ArmLeft if o.holds.is_some() => 1.0,
            Piece::ArmRight if o.holds.is_some() => 1.0,
            Piece::ArmLeft => -swing * 0.45 * step,
            Piece::ArmRight if o.body.pours != Pours::Nothing => 1.25,
            Piece::ArmRight if o.body.tool != Tool::Hands => 0.55 + swing * 0.12 * step,
            Piece::ArmRight => swing * 0.45 * step,
            Piece::Trunk => -0.03 * step,
            Piece::Head => f.pitch * 0.6,
        };
        let leg = matches!(which, Piece::LegLeft | Piece::LegRight);
        place.y -= if leg { 0.38 } else { 0.42 } * low;
        let size = if leg { Vec3::new(1.0, 1.0 - 0.43 * low, 1.0) } else { Vec3::ONE };
        *at = Transform::from_translation(place).with_rotation(Quat::from_rotation_x(turn)).with_scale(size);
    }
    for (TheirTool(seat, tool), mut shown) in &mut in_hand {
        let yes = others.iter().any(|o| o.seat == *seat && o.body.tool == *tool && o.holds.is_none());
        shown.set_if_neq(if yes { Visibility::Inherited } else { Visibility::Hidden });
    }
}
