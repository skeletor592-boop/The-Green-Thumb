//! How the ten boxes at the bottom look (`crate::bar`), and their little pictures: each is drawn from
//! the model of the thing itself, once, on a thread of its own when it is first needed.

use super::{CREAM, PLATE, Shows};
use crate::{
    bag::Held,
    bar::BOXES,
    cans::CanKind,
    game::Game,
    keys::Do,
    scene::picture_of,
    shape::Shape,
    stock::Item,
};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
};

/// How large a box is, its edge, and the gap to the next.
const BOX: f32 = 56.0;
const EDGE: f32 = 3.0;
const GAP: f32 = 4.0;
/// From the bottom of the screen.
pub const UNDER: f32 = 12.0;
/// Where writing over the boxes begins.
pub const OVER: f32 = UNDER + BOX + 8.0;
/// Pixels of a picture along each side, and how many finer ones each is made of.
const SIDE: usize = 128;
const FINER: usize = 2;

const SEEN: Color = Color::WHITE;
/// A thing of which none is left.
const FAINT: Color = Color::srgba(1.0, 1.0, 1.0, 0.3);
const REST: Color = Color::srgba(0.95, 0.92, 0.82, 0.14);
/// The box whose thing was put away.
const PUT_AWAY: Color = Color::srgba(0.965, 0.933, 0.867, 0.6);

#[derive(Component)]
pub struct Cell(usize);
#[derive(Component)]
pub struct Inside(usize);
#[derive(Component)]
pub enum Notes {
    Key(usize),
    Many(usize),
}

enum Drawing {
    Begun(Task<Vec<u8>>),
    Done(Handle<Image>),
}

/// The pictures that were needed so far.
#[derive(Resource, Default)]
pub struct Pictures(Vec<(Held, Drawing)>);

impl Pictures {
    /// The picture of a thing, once it is drawn.
    pub fn of(&mut self, what: Held) -> Option<Handle<Image>> {
        let at = self.0.iter().position(|p| p.0 == what).unwrap_or_else(|| {
            self.0.push((what, Drawing::Begun(AsyncComputeTaskPool::get().spawn(async move { draw(&picture_of(what)) }))));
            self.0.len() - 1
        });
        if let Drawing::Done(handle) = &self.0[at].1 { Some(handle.clone()) } else { None }
    }

    /// The same, if it is there already.
    pub fn drawn(&self, what: Held) -> Option<Handle<Image>> {
        self.0.iter().find_map(|(of, drawing)| if let Drawing::Done(handle) = drawing && *of == what { Some(handle.clone()) } else { None })
    }

    /// Hands over what is drawn, and begins with the next one, so that the bag is full before it is
    /// first opened. One after the other: there are many, and the game is to start quickly.
    fn go_on(&mut self, images: &mut Assets<Image>) {
        for (_, drawing) in &mut self.0 {
            if let Drawing::Begun(task) = drawing && let Some(bytes) = check_ready(task) {
                let size = Extent3d { width: SIDE as u32, height: SIDE as u32, depth_or_array_layers: 1 };
                *drawing = Drawing::Done(images.add(Image::new(size, TextureDimension::D2, bytes, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)));
            }
        }
        if self.0.iter().all(|p| matches!(p.1, Drawing::Done(_)))
            && let Some(next) = std::iter::once(None).chain(Item::known().map(Some)).find(|what| self.0.iter().all(|p| p.0 != *what))
        {
            self.of(next);
        }
    }
}

pub fn build(c: &mut ChildSpawnerCommands) {
    let row = Node { position_type: PositionType::Absolute, left: px(0.0), right: px(0.0), bottom: px(UNDER), justify_content: JustifyContent::Center, column_gap: px(GAP), ..default() };
    c.spawn((Shows::Boxes, row)).with_children(|c| {
        for i in 0..BOXES {
            let cell = Node { width: px(BOX), height: px(BOX), border: UiRect::all(px(EDGE)), border_radius: BorderRadius::all(px(8.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() };
            c.spawn((Cell(i), cell, BackgroundColor(PLATE), BorderColor::all(REST))).with_children(|c| {
                c.spawn((Inside(i), ImageNode::default(), Node { width: px(44.0), height: px(44.0), display: Display::None, ..default() }));
                let note = |what: Notes, at: Node| (what, Text::new(""), TextFont::from_font_size(13.0), TextColor(CREAM), TextShadow { offset: Vec2::splat(1.0), color: Color::BLACK }, Node { position_type: PositionType::Absolute, ..at });
                c.spawn(note(Notes::Key(i), Node { left: px(3.0), top: px(0.0), ..default() }));
                c.spawn(note(Notes::Many(i), Node { right: px(3.0), bottom: px(0.0), ..default() }));
            });
        }
    });
}

/// How much there is of what lies in a box, in a word.
pub fn many(game: &Game, what: Item) -> String {
    let p = &game.play;
    match what {
        Item::Can(CanKind::Hose) if p.has_hose() => String::new(),
        Item::Can(k) if p.stock.count(what) > 0 => format!("{:.0}%", p.full(k) * 100.0),
        Item::Gear(_) => String::new(),
        _ if p.creative() => String::new(),
        _ => p.stock.amount(what, p.units),
    }
}

pub fn show(
    game: Res<Game>,
    mut pictures: ResMut<Pictures>,
    mut images: ResMut<Assets<Image>>,
    mut cells: Query<(&Cell, &mut BorderColor)>,
    mut inside: Query<(&Inside, &mut ImageNode, &mut Node)>,
    mut notes: Query<(&Notes, &mut Text)>,
) {
    let bar = &game.play.bar;
    for (cell, mut edge) in &mut cells {
        edge.set_if_neq(BorderColor::all(if cell.0 != bar.at { REST } else if bar.away { PUT_AWAY } else { CREAM }));
    }
    pictures.go_on(&mut images);
    for (cell, mut image, mut node) in &mut inside {
        let what = bar.boxes[cell.0];
        let picture = what.and_then(|what| pictures.of(Some(what)));
        let display = if picture.is_some() { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        let none = what.is_some_and(|item| game.play.stock.count(item) == 0);
        let tint = if none { FAINT } else { SEEN };
        if let Some(picture) = picture && (image.image != picture || image.color != tint) {
            (image.image, image.color) = (picture, tint);
        }
    }
    for (note, mut text) in &mut notes {
        let now = match note {
            // (A controller goes along the boxes: there are no buttons for each.)
            Notes::Key(_) if game.pad => String::new(),
            Notes::Key(i) => game.prompt(Do::Box(*i as u8)),
            Notes::Many(i) => bar.boxes[*i].map_or(String::new(), |what| many(&game, what)),
        };
        if text.0 != now {
            text.0 = now;
        }
    }
}

/// Draws a thing as seen a little from above, on nothing.
fn draw(shapes: &[Shape]) -> Vec<u8> {
    const WIDE: usize = SIDE * FINER;
    /// How much of the picture it fills.
    const FILLS: f32 = 0.94;
    let turn = Quat::from_rotation_x(0.42) * Quat::from_rotation_y(-0.6);
    let sun = Vec3::new(-0.45, 0.7, 0.55).normalize();
    let placed: Vec<Vec<Vec3>> = shapes.iter().map(|s| s.pos.iter().map(|p| turn * Vec3::from_array(*p)).collect()).collect();
    let (lo, hi) = placed.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    let (middle, size) = ((lo + hi) * 0.5, (hi - lo).truncate().max_element().max(1e-4));
    let by = WIDE as f32 * FILLS / size;
    let mut dots = vec![(f32::MIN, Vec3::ZERO); WIDE * WIDE];
    for (shape, at) in shapes.iter().zip(&placed) {
        for t in shape.idx.as_chunks::<3>().0 {
            let corner = |k: usize| {
                let i = t[k] as usize;
                let p = (at[i] - middle) * by;
                let n = turn * Vec3::from_array(shape.nor[i]);
                // Leaves are seen from both sides.
                let light = 0.55 + 0.95 * n.dot(sun).max(n.dot(-sun) * 0.45);
                let c = shape.col[i];
                (Vec3::new(p.x + WIDE as f32 * 0.5, WIDE as f32 * 0.5 - p.y, p.z), Vec3::new(c[0], c[1], c[2]) * light)
            };
            let [a, b, c] = [corner(0), corner(1), corner(2)];
            let side = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p);
            let (pa, pb, pc) = (a.0.truncate(), b.0.truncate(), c.0.truncate());
            let all = side(pa, pb, pc);
            if all.abs() < 1e-6 {
                continue;
            }
            let (low, high) = (pa.min(pb).min(pc).max(Vec2::ZERO), pa.max(pb).max(pc).min(Vec2::splat(WIDE as f32 - 1.0)));
            for y in low.y as usize..=high.y.max(0.0) as usize {
                for x in low.x as usize..=high.x.max(0.0) as usize {
                    let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let (u, v) = (side(pb, pc, q) / all, side(pc, pa, q) / all);
                    let w = 1.0 - u - v;
                    if u < 0.0 || v < 0.0 || w < 0.0 {
                        continue;
                    }
                    let deep = a.0.z * u + b.0.z * v + c.0.z * w;
                    let dot = &mut dots[y * WIDE + x];
                    if deep > dot.0 {
                        *dot = (deep, a.1 * u + b.1 * v + c.1 * w);
                    }
                }
            }
        }
    }
    let mut out = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (mut sum, mut hits) = (Vec3::ZERO, 0.0);
            for k in 0..FINER * FINER {
                let (deep, colour) = dots[(y * FINER + k / FINER) * WIDE + x * FINER + k % FINER];
                if deep > f32::MIN {
                    (sum, hits) = (sum + colour, hits + 1.0);
                }
            }
            let c = Color::linear_rgb(sum.x / f32::max(hits, 1.0), sum.y / f32::max(hits, 1.0), sum.z / f32::max(hits, 1.0)).to_srgba();
            out.extend([c.red, c.green, c.blue, hits / (FINER * FINER) as f32].map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_has_a_picture_that_can_be_seen() {
        for what in std::iter::once(None).chain(Item::known().map(Some)) {
            let picture = draw(&picture_of(what));
            assert_eq!(picture.len(), SIDE * SIDE * 4);
            let solid = picture.as_chunks::<4>().0.iter().filter(|p| p[3] > 100).count();
            // (A cutting of a climber is thin.)
            let least = if matches!(what, Some(Item::Cutting(_))) { 56 } else { 36 };
            assert!(solid > SIDE * SIDE / least, "{what:?} covers {solid}");
            let light = picture.as_chunks::<4>().0.iter().filter(|p| p[3] > 100).map(|p| p[0].max(p[1]).max(p[2]) as usize).sum::<usize>() / solid;
            assert!(light > 45, "{what:?} is too dark: {light}");
        }
    }

    #[test]
    fn the_boxes_fit_beside_the_controls() {
        let wide = BOXES as f32 * (BOX + GAP) - GAP;
        assert!(wide < oz_shell::fit::DRAWN_FOR.x - 2.0 * 260.0);
    }
}
