//! Puts a description of the whole window on the screen. Screens say every time what everything
//! should look like, as a tree of [`El`]; [`fit`] changes only what is different from before, so
//! saying it anew costs next to nothing, and colors ease from one to the next by themselves.

use crate::{act::Act, face::Faces, water::Water};
use bevy::{
    ecs::relationship::Relationship,
    prelude::*,
    text::LineHeight,
    ui::{FocusPolicy, UiSystems},
};
use std::collections::HashMap;

pub mod hue {
    use bevy::prelude::Color;
    const fn hex(c: u32) -> Color {
        Color::srgb((c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0)
    }
    pub const NIGHT: Color = hex(0x070D18);
    pub const PANEL: Color = Color::srgba(0.065, 0.105, 0.175, 0.90);
    pub const RAISED: Color = Color::srgba(0.105, 0.160, 0.250, 0.94);
    pub const LIFTED: Color = Color::srgba(0.150, 0.220, 0.330, 0.97);
    pub const SOLID: Color = hex(0x101B2D);
    pub const EDGE: Color = Color::srgba(0.45, 0.62, 0.85, 0.16);
    pub const INK: Color = hex(0xE8F0FA);
    pub const SOFT: Color = hex(0xA9B9D0);
    pub const DIM: Color = hex(0x7D90AD);
    pub const AQUA: Color = hex(0x3FDCC8);
    pub const BLUE: Color = hex(0x5C9DFF);
    pub const AMBER: Color = hex(0xFFB95E);
    pub const RED: Color = hex(0xFF7B7B);
    pub const GREEN: Color = hex(0x7BE08A);
    pub const PINK: Color = hex(0xFF7FB0);
    pub const DARK: Color = hex(0x06121A);
    /// For people.
    pub const PEOPLE: [Color; 10] = [hex(0x3FDCC8), hex(0x5C9DFF), hex(0xFFB95E), hex(0xFF7FB0), hex(0x7BE08A), hex(0xB18CFF), hex(0xFF8A5C), hex(0x67D7F5), hex(0xF2E266), hex(0xE58CE8)];
    pub fn person(n: u8) -> Color {
        PEOPLE[n as usize % PEOPLE.len()]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    pub text: String,
    pub size: f32,
    pub bold: bool,
    pub wrap: bool,
    pub centre: bool,
}

/// What can be scrolled, by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Area {
    Home,
    Files,
    Chat,
    People,
    Over,
    Places,
}

/// One thing on the screen, and what is in it.
#[derive(Clone, Debug)]
pub struct El {
    pub node: Node,
    pub back: Color,
    pub edge: Color,
    pub ink: Color,
    pub glow: Color,
    pub words: Option<Words>,
    pub picture: Option<Handle<Image>>,
    pub act: Option<Act>,
    /// Which one it is among others that come and go; 0 where the place says it.
    pub key: u64,
    /// Nothing behind it can be pressed.
    pub blocks: bool,
    pub area: Option<Area>,
    pub water: bool,
    /// Eases in when it appears.
    pub rises: bool,
    pub above: i32,
    pub kids: Vec<El>,
}

pub fn el() -> El {
    El {
        node: Node { flex_shrink: 0.0, ..default() },
        back: Color::NONE,
        edge: Color::NONE,
        ink: Color::NONE,
        glow: Color::NONE,
        words: None,
        picture: None,
        act: None,
        key: 0,
        blocks: false,
        area: None,
        water: false,
        rises: false,
        above: 0,
        kids: Vec::new(),
    }
}

pub fn row() -> El {
    let mut e = el();
    e.node.align_items = AlignItems::Center;
    e
}

pub fn col() -> El {
    let mut e = el();
    e.node.flex_direction = FlexDirection::Column;
    e
}

pub fn text(words: impl Into<String>, size: f32, ink: Color) -> El {
    let mut e = el();
    e.ink = ink;
    e.words = Some(Words { text: words.into(), size, bold: false, wrap: false, centre: false });
    e
}

pub fn bold(words: impl Into<String>, size: f32, ink: Color) -> El {
    let mut e = text(words, size, ink);
    if let Some(w) = &mut e.words {
        w.bold = true;
    }
    e
}

pub fn icon(which: char, size: f32, ink: Color) -> El {
    text(which, size, ink)
}

/// Takes what room is left.
pub fn space() -> El {
    el().grow()
}

impl El {
    pub fn kid(mut self, kid: El) -> Self {
        self.kids.push(kid);
        self
    }
    pub fn maybe(mut self, kid: Option<El>) -> Self {
        self.kids.extend(kid);
        self
    }
    pub fn kids(mut self, kids: impl IntoIterator<Item = El>) -> Self {
        self.kids.extend(kids);
        self
    }
    pub fn gap(mut self, px: f32) -> Self {
        (self.node.row_gap, self.node.column_gap) = (Val::Px(px), Val::Px(px));
        self
    }
    pub fn pad(mut self, x: f32, y: f32) -> Self {
        self.node.padding = UiRect::axes(Val::Px(x), Val::Px(y));
        self
    }
    pub fn wide(mut self, px: f32) -> Self {
        self.node.width = Val::Px(px);
        self
    }
    pub fn high(mut self, px: f32) -> Self {
        self.node.height = Val::Px(px);
        self
    }
    pub fn full(mut self) -> Self {
        self.node.width = Val::Percent(100.0);
        self
    }
    pub fn tall(mut self) -> Self {
        self.node.height = Val::Percent(100.0);
        self
    }
    /// Takes what room is left, and no more however much is in it.
    pub fn grow(mut self) -> Self {
        (self.node.flex_grow, self.node.flex_shrink, self.node.flex_basis) = (1.0, 1.0, Val::Px(0.0));
        (self.node.min_width, self.node.min_height) = (Val::Px(0.0), Val::Px(0.0));
        self
    }
    pub fn round(mut self, px: f32) -> Self {
        self.node.border_radius = BorderRadius::all(Val::Px(px));
        self
    }
    pub fn back(mut self, color: Color) -> Self {
        self.back = color;
        self
    }
    pub fn edge(mut self, color: Color) -> Self {
        self.node.border = UiRect::all(Val::Px(1.5));
        self.edge = color;
        self
    }
    pub fn glow(mut self, color: Color) -> Self {
        self.glow = color;
        self
    }
    pub fn act(mut self, act: Act) -> Self {
        self.act = Some(act);
        self
    }
    pub fn key(mut self, key: u64) -> Self {
        self.key = key.max(1);
        self
    }
    pub fn wraps(mut self) -> Self {
        self.node.flex_shrink = 1.0;
        if let Some(w) = &mut self.words {
            w.wrap = true;
        }
        self
    }
    pub fn centre(mut self) -> Self {
        if let Some(w) = &mut self.words {
            w.centre = true;
        }
        (self.node.align_items, self.node.justify_content) = (AlignItems::Center, JustifyContent::Center);
        self
    }
    pub fn clip(mut self) -> Self {
        self.node.overflow = Overflow::clip();
        self
    }
    pub fn scrolls(mut self, area: Area) -> Self {
        self.node.overflow = Overflow::scroll_y();
        self.area = Some(area);
        self
    }
    pub fn at(mut self, left: Val, top: Val) -> Self {
        (self.node.position_type, self.node.left, self.node.top) = (PositionType::Absolute, left, top);
        self
    }
    pub fn rises(mut self) -> Self {
        self.rises = true;
        self
    }
    pub fn blocks(mut self) -> Self {
        self.blocks = true;
        self
    }
    pub fn above(mut self, z: i32) -> Self {
        self.above = z;
        self
    }
    pub fn node(mut self, change: impl FnOnce(&mut Node)) -> Self {
        change(&mut self.node);
        self
    }

    fn is_like(&self, old: &El) -> bool {
        self.key == old.key && self.words.is_some() == old.words.is_some() && self.picture.is_some() == old.picture.is_some() && self.water == old.water && self.area == old.area
    }
}

/// What an entity was last told to be. (Its `kids` are entities, and empty here.)
#[derive(Component)]
struct Made(El);

/// Colors on their way to what they should be.
#[derive(Component)]
struct Tint {
    back: Color,
    edge: Color,
    ink: Color,
    glow: Color,
}

/// How far something new still has to come, 1 to 0.
#[derive(Component)]
struct Rising(f32);

#[derive(Component)]
pub struct Root;

/// Where a scrolled area is and wants to be.
#[derive(Component)]
pub struct Scroller {
    pub area: Area,
    pub want: f32,
    /// At the end, so it follows what is added.
    pub ends: bool,
}

/// Things are still moving, so frames should keep coming.
#[derive(Resource, Default)]
pub struct Moving(pub bool);

/// Less motion, for those who want it.
#[derive(Resource, Default)]
pub struct Calm(pub bool);

/// Where the scrolled areas are: (position, height, height of what is in them), in our pixels.
#[derive(Resource, Default)]
pub struct Areas(pub HashMap<Area, (f32, f32, f32)>);

fn font(faces: &Faces, w: &Words) -> TextFont {
    TextFont { font: if w.bold { faces.bold.clone() } else { faces.text.clone() }, font_size: FontSize::Px(w.size), ..default() }
}

fn layout(w: &Words) -> TextLayout {
    TextLayout::new(if w.centre { Justify::Center } else { Justify::Left }, if w.wrap { LineBreak::WordOrCharacter } else { LineBreak::NoWrap })
}

fn glow(color: Color) -> BoxShadow {
    BoxShadow::new(color, Val::ZERO, Val::ZERO, Val::Px(1.0), Val::Px(14.0))
}

/// `fades`: it is in something that eases in.
fn spawn(world: &mut World, el: &El, faces: &Faces, fades: bool) -> Entity {
    let rises = el.rises && !world.resource::<Calm>().0;
    let fades = fades || rises;
    let start = |c: Color| if fades { c.with_alpha(0.0) } else { c };
    let tint = Tint { back: el.back, edge: el.edge, ink: el.ink, glow: el.glow };
    let mut e = world.spawn((el.node.clone(), BackgroundColor(start(el.back)), BorderColor::all(start(el.edge)), tint, ZIndex(el.above)));
    if let Some(w) = &el.words {
        e.insert((Text::new(w.text.clone()), font(faces, w), layout(w), TextColor(start(el.ink)), LineHeight::RelativeToFont(1.32)));
    }
    if let Some(picture) = &el.picture {
        e.insert(ImageNode::new(picture.clone()));
    }
    if el.glow != Color::NONE {
        e.insert(glow(start(el.glow)));
    }
    if el.act.is_some() || el.blocks {
        e.insert((Interaction::None, FocusPolicy::Block));
    }
    if let Some(act) = &el.act {
        e.insert(act.clone());
    }
    if let Some(area) = el.area {
        e.insert((Scroller { area, want: 0.0, ends: true }, ScrollPosition::default()));
    }
    if rises {
        e.insert((Rising(1.0), UiTransform::from_translation(Val2::px(0.0, 14.0))));
    }
    let id = e.id();
    if el.water {
        world.run_system_cached_with(crate::water::pour, id).ok();
    }
    let kids: Vec<Entity> = el.kids.iter().map(|kid| spawn(world, kid, faces, fades)).collect();
    if let Ok(mut e) = world.get_entity_mut(id) {
        e.insert(Made(bare(el))).add_children(&kids);
    }
    id
}

/// Without what is in it.
fn bare(el: &El) -> El {
    El {
        node: el.node.clone(),
        words: el.words.clone(),
        picture: el.picture.clone(),
        act: el.act.clone(),
        kids: Vec::new(),
        ..*el
    }
}

fn change(world: &mut World, id: Entity, el: &El, faces: &Faces) {
    let Ok(mut e) = world.get_entity_mut(id) else { return };
    let Some(Made(old)) = e.take::<Made>() else { return };
    if old.node != el.node {
        e.insert(el.node.clone());
    }
    if (old.back, old.edge, old.ink, old.glow) != (el.back, el.edge, el.ink, el.glow) {
        e.insert(Tint { back: el.back, edge: el.edge, ink: el.ink, glow: el.glow });
        if el.glow != Color::NONE && !e.contains::<BoxShadow>() {
            e.insert(glow(el.glow.with_alpha(0.0)));
        }
    }
    if old.words != el.words
        && let (Some(was), Some(w)) = (&old.words, &el.words)
    {
        if was.text != w.text
            && let Some(mut text) = e.get_mut::<Text>()
        {
            text.0.clone_from(&w.text);
        }
        if (was.size, was.bold) != (w.size, w.bold) {
            e.insert(font(faces, w));
        }
        if (was.wrap, was.centre) != (w.wrap, w.centre) {
            e.insert(layout(w));
        }
    }
    if old.picture != el.picture
        && let Some(picture) = &el.picture
    {
        e.insert(ImageNode::new(picture.clone()));
    }
    if old.above != el.above {
        e.insert(ZIndex(el.above));
    }
    if old.act != el.act || old.blocks != el.blocks {
        match &el.act {
            Some(act) => e.insert(act.clone()),
            None => e.remove::<Act>(),
        };
        if el.act.is_some() || el.blocks {
            e.insert_if_new((Interaction::None, FocusPolicy::Block));
        } else {
            e.remove::<(Interaction, FocusPolicy)>();
        }
    }
    e.insert(Made(bare(el)));
    fit(world, id, &el.kids, faces);
}

/// Makes the children of `parent` what `kids` says.
pub fn fit(world: &mut World, parent: Entity, kids: &[El], faces: &Faces) {
    let before: Vec<Entity> = world.get::<Children>(parent).map(|c| c.iter().collect()).unwrap_or_default();
    let mut keyed: HashMap<u64, Entity> = HashMap::new();
    let mut plain: std::collections::VecDeque<Entity> = std::collections::VecDeque::new();
    for id in &before {
        match world.get::<Made>(*id).map(|m| m.0.key) {
            Some(key) if key != 0 => {
                keyed.insert(key, *id);
            }
            _ => plain.push_back(*id),
        }
    }
    let mut now = Vec::with_capacity(kids.len());
    for kid in kids {
        let old = if kid.key != 0 { keyed.remove(&kid.key) } else { plain.pop_front() };
        match old {
            Some(id) if world.get::<Made>(id).is_some_and(|m| kid.is_like(&m.0)) => {
                change(world, id, kid, faces);
                now.push(id);
            }
            old => {
                if let Some(id) = old {
                    world.despawn(id);
                }
                now.push(spawn(world, kid, faces, false));
            }
        }
    }
    for id in keyed.into_values().chain(plain) {
        world.despawn(id);
    }
    if now != before {
        world.entity_mut(parent).replace_children(&now);
    }
}

fn toward(from: Color, to: Color, k: f32) -> Color {
    // (Between something and nothing only how much of it there is changes.)
    let (a, b) = (from.to_srgba(), to.to_srgba());
    let (a, b) = (if a.alpha <= 0.0 { b.with_alpha(0.0) } else { a }, if b.alpha <= 0.0 { a.with_alpha(0.0) } else { b });
    if (a.to_vec4() - b.to_vec4()).abs().max_element() < 0.006 { to } else { a.mix(&b, k).into() }
}

#[allow(clippy::type_complexity)]
fn ease(
    mut commands: Commands,
    time: Res<Time<Real>>,
    calm: Res<Calm>,
    mut moving: ResMut<Moving>,
    mut tints: Query<(&Tint, &mut BackgroundColor, &mut BorderColor, Option<&mut TextColor>, Option<&mut BoxShadow>)>,
    mut rising: Query<(Entity, &mut Rising, &mut UiTransform)>,
) {
    let dt = time.delta_secs().min(0.05);
    let k = if calm.0 { 1.0 } else { 1.0 - (-dt * 22.0).exp() };
    for (tint, mut back, mut edge, ink, shadow) in &mut tints {
        if back.0 != tint.back {
            back.0 = toward(back.0, tint.back, k);
            moving.0 = true;
        }
        if edge.top != tint.edge {
            *edge = BorderColor::all(toward(edge.top, tint.edge, k));
            moving.0 = true;
        }
        if let Some(mut ink) = ink
            && ink.0 != tint.ink
        {
            ink.0 = toward(ink.0, tint.ink, k);
            moving.0 = true;
        }
        if let Some(mut shadow) = shadow
            && let Some(style) = shadow.bypass_change_detection().0.first().map(|s| s.color)
            && style != tint.glow
        {
            *shadow = glow(toward(style, tint.glow, k));
            moving.0 = true;
        }
    }
    for (id, mut rise, mut transform) in &mut rising {
        rise.0 = (rise.0 - dt * 5.0).max(0.0);
        transform.translation = Val2::px(0.0, 14.0 * rise.0 * rise.0);
        moving.0 = true;
        if rise.0 <= 0.0 {
            commands.entity(id).remove::<Rising>();
        }
    }
}

/// Scrolling glides to where it should be, and stays at the end where it was at the end.
fn glide(time: Res<Time<Real>>, calm: Res<Calm>, mut moving: ResMut<Moving>, mut areas: ResMut<Areas>, mut scrollers: Query<(&mut Scroller, &mut ScrollPosition, &ComputedNode)>) {
    areas.0.clear();
    let k = if calm.0 { 1.0 } else { 1.0 - (-time.delta_secs().min(0.05) * 20.0).exp() };
    for (mut s, mut at, node) in &mut scrollers {
        let (high, inside) = (node.size().y * node.inverse_scale_factor, node.content_size().y * node.inverse_scale_factor);
        let most = (inside - high).max(0.0);
        if s.area == Area::Chat && s.ends {
            s.want = most;
        }
        s.want = s.want.clamp(0.0, most);
        s.ends = s.want >= most - 2.0;
        let gap = s.want - at.0.y;
        if gap.abs() > 0.4 {
            at.0.y += gap * k;
            moving.0 = true;
        } else if gap != 0.0 {
            at.0.y = s.want;
        }
        areas.0.insert(s.area, (at.0.y, high, inside));
    }
}

/// The nearest scrolled area something is in.
pub fn area_of(mut id: Entity, parents: &Query<&ChildOf>, scrollers: &Query<&mut Scroller>) -> Option<Entity> {
    loop {
        if scrollers.contains(id) {
            return Some(id);
        }
        id = parents.get(id).ok()?.get();
    }
}

pub fn install(app: &mut App) {
    app.init_resource::<Moving>().init_resource::<Calm>().init_resource::<Areas>();
    app.add_systems(PostUpdate, (ease, glide.after(UiSystems::Layout)));
    app.world_mut().resource_mut::<Assets<Water>>();
}

/// A bar that shows how much of something is there.
pub fn bar(share: f32, color: Color, high: f32) -> El {
    el().full().high(high).round(high * 0.5).back(hue::NIGHT.with_alpha(0.75)).clip().kid(el().tall().round(high * 0.5).back(color).node(|n| n.width = Val::Percent(share.clamp(0.0, 1.0) * 100.0)))
}
