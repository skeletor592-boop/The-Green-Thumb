//! Sitting down at the computer: the eye goes to the chair and leans in until the screen fills the
//! picture. The page (`face/books.rs`) then lies on that screen exactly, and stays as sharp as all writing.

use super::{Eye, Idle, InUse};
use crate::{
    books::Book,
    game::{Game, Home},
    house::House,
    shape::smooth,
};
use bevy::{prelude::*, window::PrimaryWindow};
use oz_shell::fit::DRAWN_FOR;

/// Seconds from standing to reading, and back.
const TAKES: f32 = 0.8;
/// The part of that in which one sits down; then one leans in.
const DOWN: f32 = 0.62;
/// The eyes of somebody who sits on the chair.
const SEATED: Vec3 = Vec3::new(17.38, 1.19, 5.88);
/// How much of the height of the picture the screen takes: a little frame is left about it.
const FILLS: f32 = 0.94;

/// The middle of the computer's screen, and how large it is.
fn screen(house: &House) -> (Vec3, Vec3) {
    let (lo, hi) = house.screen.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(Vec3::from_array(*p)), hi.max(Vec3::from_array(*p))));
    (Vec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, lo.z), hi - lo)
}

/// How far before a screen so high the eye has to be, for it to fill so much of a picture of that angle.
fn before(high: f32, view: f32, fills: f32) -> f32 {
    high / (2.0 * (view * 0.5).tan() * fills)
}

/// Where the eye is when it is `seat` of the way from standing at `from` to reading.
fn on_the_way(seat: f32, from: Transform, screen: Vec3, reading: Vec3) -> Transform {
    let (down, in_) = (smooth(seat / DOWN), smooth((seat - DOWN) / (1.0 - DOWN)));
    let seated = Transform::from_translation(SEATED).looking_at(screen, Vec3::Y);
    let read = Transform::from_translation(reading).looking_to(Vec3::Z, Vec3::Y);
    let (at, turned) = (from.translation.lerp(SEATED, down), from.rotation.slerp(seated.rotation, down));
    Transform::from_translation(at.lerp(reading, in_)).with_rotation(turned.slerp(read.rotation, in_))
}

/// Sits down while the computer is in use, and gets up after. Runs when the eye is where the player stands.
pub fn sit(
    time: Res<Time>,
    home: Res<Home>,
    mut game: ResMut<Game>,
    scale: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut eyes: Query<&mut Transform, With<Eye>>,
    mut idle: Query<&mut Visibility, (With<Idle>, Without<InUse>)>,
    mut in_use: Query<&mut Visibility, (With<InUse>, Without<Idle>)>,
) {
    let there = game.book.as_ref().is_some_and(|b| b.book == Book::Computer);
    if game.fresh && !there {
        game.seat = 0.0;
    }
    let step = time.delta_secs() / TAKES;
    let seat = (game.seat + if there { step } else { -step }).clamp(0.0, 1.0);
    if game.seat != seat {
        game.seat = seat;
    }
    let reads = there && game.seated();
    for mut shown in &mut idle {
        shown.set_if_neq(if reads { Visibility::Hidden } else { Visibility::Inherited });
    }
    for mut shown in &mut in_use {
        shown.set_if_neq(if reads { Visibility::Inherited } else { Visibility::Hidden });
    }
    let (Ok(mut eye), Ok(window)) = (eyes.single_mut(), windows.single()) else { return };
    if seat <= 0.0 {
        return;
    }
    // (In a window of another shape the page is smaller than the window, and so has the screen to be.)
    let (middle, size) = screen(&home.house);
    let fills = FILLS * DRAWN_FOR.y * scale.0 / window.height().max(1.0);
    let reading = middle - Vec3::Z * before(size.y, game.settings.picture.view.to_radians(), fills);
    *eye = on_the_way(seat, *eye, middle, reading);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{face::PAGE, testing::home};

    #[test]
    fn the_page_fits_on_the_screen_in_every_angle_of_view() {
        let (_, size) = screen(&home().house);
        // The screen in pixels of the size the page is drawn for.
        let high = FILLS * DRAWN_FOR.y;
        let wide = high * size.x / size.y;
        assert!(PAGE.x <= wide && PAGE.y <= high && wide <= DRAWN_FOR.x, "{wide} x {high}");
        for view in [45.0_f32, 60.0, 90.0] {
            let far = before(size.y, view.to_radians(), FILLS);
            // Clear of what is shown before the page, and not through the back of the chair.
            assert!(far > super::super::ring::BEHIND + 0.01 && far < 0.6, "{view}: {far}");
        }
    }

    #[test]
    fn one_sits_down_first_and_ends_straight_before_the_screen() {
        let (middle, _) = screen(&home().house);
        let from = Transform::from_xyz(16.6, 1.62, 5.4).looking_at(middle, Vec3::Y);
        let reading = middle - Vec3::Z * 0.35;
        let at = |seat| on_the_way(seat, from, middle, reading);
        assert!(at(0.0).translation.distance(from.translation) < 1e-4);
        assert!(at(DOWN).translation.distance(SEATED) < 1e-3);
        assert!(at(1.0).translation.distance(reading) < 1e-4 && at(1.0).forward().dot(Vec3::Z) > 0.9999);
        // Never a leap.
        for i in 0..100 {
            let s = i as f32 / 100.0;
            assert!(at(s).translation.distance(at(s + 0.01).translation) < 0.06, "{s}");
        }
    }
}
