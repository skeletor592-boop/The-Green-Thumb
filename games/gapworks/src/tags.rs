//! Small labels that stay on something in the 3D world: which channel a motor listens to, and
//! whose machine that is. Also the frame counter and the curtain between sets.

use crate::{bench::Tool, drive::View, game::Game, net::Phase, table::CHANNEL, ui::*};
use bevy::prelude::*;
use oz_brick::build::Source;

#[derive(Component)]
pub struct Tag(usize);
#[derive(Component)]
pub struct Counter;
#[derive(Component)]
pub struct Curtain;
#[derive(Component)]
pub struct Where;

pub fn setup(mut commands: Commands) {
    commands.spawn((Counter, GlobalZIndex(40), Text::new(""), TextFont::from_font_size(15.0), TextColor(Color::WHITE), Node { position_type: PositionType::Absolute, right: px(6.0), top: px(2.0), ..default() }));
    let all = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() };
    commands.spawn((Curtain, GlobalZIndex(50), all, BackgroundColor(INK))).with_children(|c| { c.spawn((Where, Text::new("Gapworks"), TextFont::from_font_size(34.0), TextColor(PLATE))); });
}

/// Hides the set until everything on it can be drawn, then lets it in.
/// While the loading screen all games share is closed, this is only darkness behind it.
pub fn curtain(v: Res<View>, shell: Res<oz_shell::curtain::Curtain>, mut all: Query<(&mut Node, &mut BackgroundColor), With<Curtain>>, mut word: Query<(&mut Text, &mut TextColor), With<Where>>) {
    let (dark, words) = if shell.open() { (INK, v.cover) } else { (Color::BLACK, 0.0) };
    for (mut n, mut c) in &mut all {
        n.display = if v.cover > 0.0 { Display::Flex } else { Display::None };
        c.0 = dark.with_alpha(v.cover);
    }
    for (mut t, mut c) in &mut word {
        if t.0 != v.scene { t.0.clone_from(&v.scene) }
        c.0 = PLATE.with_alpha(words);
    }
}

pub fn counter(g: Res<Game>, time: Res<Time<Real>>, mut all: Query<&mut Text, With<Counter>>, mut sum: Local<(f32, u32)>) {
    sum.0 += time.delta_secs();
    sum.1 += 1;
    let Ok(mut t) = all.single_mut() else { return };
    if !g.settings.fps { if !t.0.is_empty() { t.0.clear() } return }
    if sum.0 > 0.5 { t.0 = format!("{:.0} fps", sum.1 as f32 / sum.0); *sum = (0.0, 0) }
}

/// Where each label hangs, what it says, its colour, and how many labels it stands above.
fn wanted(g: &Game) -> Vec<(Vec3, String, Color, f32)> {
    if g.building() && g.bench.tool == Tool::Wire && g.settings.wire_marks {
        let b = &g.bench.build;
        return b.wires.iter().enumerate().filter_map(|(i, w)| {
            let Source::Channel(c) = w.from else { return None };
            let at = b.get(w.to)?.centre();
            let c8 = CHANNEL[c as usize % 8];
            // Several channels on one part are stacked.
            let under = b.wires[..i].iter().filter(|o| o.to == w.to && matches!(o.from, Source::Channel(_))).count();
            Some((at + Vec3::Y * 1.4, format!("{}{}", c + 1, if w.gain < 0.0 { " back" } else { "" }), Color::srgb_u8(c8[0], c8[1], c8[2]), under as f32))
        }).collect();
    }
    if let (Some(o), Some(p), true) = (&g.online, &g.play, g.driving()) && o.room.phase == Phase::Drive {
        return o.room.players.iter().filter_map(|q| {
            let m = q.machine? as usize;
            (m < p.builds.len() && q.id != o.me && !(p.is_battle() && p.now.fell[m]) && p.now.finished.get(m)?.is_none()).then(|| (p.focus(m) + Vec3::Y * 5.0, q.name.clone(), crate::hud::colour_of(p, Some(&o.room.players), m), 0.0))
        }).collect();
    }
    if let Some(p) = g.play.as_ref().filter(|p| g.driving() && p.is_contest()) {
        return (0..p.builds.len()).filter(|m| *m != p.me && !p.now.fell[*m]).map(|m| (p.focus(m) + Vec3::Y * 5.0, p.builds[m].name.clone(), crate::hud::colour_of(p, None, m), 0.0)).collect();
    }
    Vec::new()
}

pub fn draw(mut commands: Commands, g: Res<Game>, eye: Query<(&Camera, &Transform), With<Camera3d>>, scale: Res<UiScale>, mut old: Query<(Entity, &Tag, &mut Node, &mut BackgroundColor, &Children)>, mut words: Query<&mut Text>) {
    let all = wanted(&g);
    let Ok((camera, from)) = eye.single() else { return };
    let from = &GlobalTransform::from(*from);
    let mut have = 0;
    let spot = |at: Vec3, row: f32| camera.world_to_viewport(from, at).ok().map(|p| p / scale.0 - Vec2::Y * row * 25.0);
    for (e, tag, mut node, mut colour, inside) in &mut old {
        have = have.max(tag.0 + 1);
        let Some((at, say, c, row)) = all.get(tag.0) else { commands.entity(e).despawn(); continue };
        match spot(*at, *row) {
            Some(p) => { node.display = Display::Flex; node.left = px(p.x.round()); node.top = px(p.y.round()) }
            None => node.display = Display::None,
        }
        colour.set_if_neq(BackgroundColor(*c));
        for w in inside.iter() { if let Ok(mut t) = words.get_mut(w) && t.0 != *say { t.0.clone_from(say) } }
    }
    for (i, (at, say, c, row)) in all.iter().enumerate().skip(have) {
        let p = spot(*at, *row).unwrap_or(Vec2::splat(-200.0));
        let node = Node { position_type: PositionType::Absolute, left: px(p.x), top: px(p.y), padding: pad(8.0, 2.0), margin: UiRect::left(px(-12.0)), ..default() };
        commands.spawn((Tag(i), Node { border_radius: BorderRadius::all(px(7.0)), ..node }, BackgroundColor(*c))).with_children(|c| { c.spawn((Text::new(say.as_str()), TextFont::from_font_size(16.0), TextColor(Color::WHITE))); });
    }
}

#[derive(Component)]
pub struct Shout(usize);
#[derive(Component)]
pub struct Red;

/// The words of a fight, and the red edge when a part of yours comes off.
pub fn shouts(mut commands: Commands, g: Res<Game>, eye: Query<(&Camera, &Transform), (With<Camera3d>, Without<Shout>)>, scale: Res<UiScale>, mut old: Query<(Entity, &Shout, &mut Node, &mut UiTransform, &mut Text, &mut TextColor, &mut TextFont, &mut TextShadow)>, mut red: Query<&mut BorderColor, With<Red>>) {
    let shown = g.driving() && !g.settings.calm;
    let hurt = if shown { g.hurt } else { 0.0 };
    match red.single_mut() {
        Ok(mut c) => { c.set_if_neq(BorderColor::all(RED.with_alpha(hurt * 0.55))); }
        Err(_) => { commands.spawn((Red, GlobalZIndex(-1), Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), border: UiRect::all(px(16.0)), ..default() }, BorderColor::all(Color::NONE))); }
    }
    let Ok((camera, from)) = eye.single() else { return };
    let from = &GlobalTransform::from(*from);
    let mut have = 0;
    for (e, n, mut node, mut turn, mut text, mut colour, mut font, mut shade) in &mut old {
        have = have.max(n.0 + 1);
        let pop = g.pops.get(n.0).filter(|_| shown);
        let Some((p, at)) = pop.and_then(|p| camera.world_to_viewport(from, p.at + Vec3::Y * p.age * 3.0).ok().map(|at| (p, at / scale.0))) else {
            if pop.is_none() { commands.entity(e).despawn() } else { node.display = Display::None }
            continue;
        };
        // Too big at first, then the right size, then gone.
        let t = p.age / 0.12;
        let grow = if t < 1.0 { t * 1.35 } else { 1.0 + 0.35 * (1.0 - t).exp() } * ((p.life - p.age) / 0.2).clamp(0.0, 1.0);
        let c = Color::srgb_u8((p.colour >> 16) as u8, (p.colour >> 8) as u8, p.colour as u8);
        (node.display, node.left, node.top) = (Display::Flex, px(at.x - 160.0), px(at.y));
        turn.scale = Vec2::splat(grow.max(0.01));
        turn.rotation = Rot2::radians(p.lean);
        if text.0 != p.say { text.0 = p.say.into() }
        colour.set_if_neq(TextColor(c));
        let size = FontSize::Px(44.0 * p.big);
        if font.font_size != size { font.font_size = size }
        shade.offset = Vec2::splat(2.0 + p.big * 1.6);
    }
    if shown {
        for i in have..g.pops.len() {
            commands.spawn((Shout(i), Text::new(""), TextFont::from_font_size(32.0), TextColor(Color::WHITE), TextShadow { offset: Vec2::splat(3.0), color: INK }, TextLayout::justify(Justify::Center), Node { position_type: PositionType::Absolute, display: Display::None, width: px(320.0), ..default() }));
        }
    }
}
