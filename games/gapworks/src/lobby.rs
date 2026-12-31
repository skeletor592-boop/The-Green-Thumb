//! Playing together on screen: opening and finding a room, the seats and rules, what is said,
//! and the table after each round.

use crate::{
    game::{Act, Field, Game, Screen},
    net::{CHEERS, HOMEMADE, HOST, MOST, Match, Phase, Player, Rules},
    panels::{Look, Put, Tab, rolling},
    ui::*,
};
use bevy::prelude::*;
use oz_brick::{level::Sport, levels};

/// The eight colours a player can have (`save::Settings::paint`).
pub const PAINT: [Color; 8] = [
    Color::srgb(0.84, 0.19, 0.16), Color::srgb(0.93, 0.45, 0.12), Color::srgb(0.96, 0.74, 0.12), Color::srgb(0.17, 0.59, 0.29),
    Color::srgb(0.10, 0.62, 0.64), Color::srgb(0.16, 0.41, 0.80), Color::srgb(0.50, 0.33, 0.75), Color::srgb(0.90, 0.40, 0.64),
];

pub fn paint(i: u8) -> Color {
    PAINT[i as usize % 8]
}

/// A little brick in somebody's colour.
pub fn brick(p: &mut Pen, c: Color, wide: f32) {
    p.node(Node { border_radius: BorderRadius::all(px(4.0)), width: px(wide), height: px(wide * 0.78), margin: UiRect::top(px(wide * 0.14)), flex_shrink: 0.0, ..default() }, BackgroundColor(c), |p| {
        for x in [0.14, 0.58] { p.node(Node { border_radius: BorderRadius::top(px(2.0)), position_type: PositionType::Absolute, left: px(wide * x), top: px(-wide * 0.13), width: px(wide * 0.28), height: px(wide * 0.14), ..default() }, BackgroundColor(c), |_| {}); }
    });
}

fn line(p: &mut Pen) {
    p.node(Node { width: Val::Percent(100.0), height: px(2.0), ..default() }, BackgroundColor(DIM), |_| {});
}

/// "3:05"
fn clock(s: f32) -> String {
    let s = s.max(0.0).ceil() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Opening a room or finding one.
pub fn entry(p: &mut Pen, l: &mut Look) {
    let g = l.g;
    let s = &g.settings;
    p.node(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, width: px(1010.0), ..default() }, (), |p| { p.text("Play together", 32.0, INK); p.press(Act::Back, "Back", DIM); });
    p.node(Node { align_items: AlignItems::Center, ..row(12.0) }, (), |p| {
        brick(p, paint(s.paint), 46.0);
        p.press(Act::Type(Field::PlayerName), &s.name, Color::WHITE);
        p.row(6.0, |p| for i in 0..8 {
            p.button(Act::Paint(i), Node { width: px(34.0), height: px(34.0), border: UiRect::all(px(3.0)), ..default() }, paint(i), |_| {}).insert(BorderColor::all(if s.paint == i { INK } else { NONE }));
        });
    });
    line(p);
    let tile = |p: &mut Pen, act: Act, word: &str, blurb: &str, colour: Color| {
        let ink = if colour == GREEN { Color::WHITE } else { INK };
        p.button(act, Node { flex_direction: FlexDirection::Column, row_gap: px(8.0), width: px(240.0), height: px(150.0), padding: pad(14.0, 10.0), ..default() }, colour, |p| {
            p.text(word, 25.0, ink);
            p.c.spawn((Text::new(blurb), TextFont::from_font_size(16.0), TextColor(ink), TextLayout::justify(Justify::Center), Node { max_width: px(212.0), ..default() }));
        });
    };
    p.node(Node { column_gap: px(16.0), ..default() }, (), |p| {
        tile(p, Act::Host, "Open a room", "You get a code to give to friends. Up to eight can play.", GREEN);
        tile(p, Act::Join, "Join a room", "Type or paste the code a friend gave you.", YELLOW);
        tile(p, Act::Go(Screen::Games), "Quick games", "Racetracks, battle, football and more, against robots.", YELLOW);
        tile(p, Act::Robots, "Robots only", "A room of rounds with three robots. No internet needed.", DIM);
    });
    p.node(Node { width: px(1010.0), justify_content: JustifyContent::SpaceBetween, ..row(10.0) }, (), |p| {
        if s.last_room.is_empty() { p.text("Everyone builds against the clock, then all drive at once.", 17.0, SOFT); }
        else { p.press(Act::Rejoin, &format!("Back into the last room ({})", s.last_room.chars().take(18).collect::<String>()), DIM); }
        let i = crate::save::rows().iter().position(|r| r.name.starts_with("Lobbies")).unwrap_or(0);
        p.press(Act::Flip(i), if s.public_lobby { "Open to the internet" } else { "This computer only" }, NONE);
    });
}

pub fn room(p: &mut Pen, l: &mut Look) {
    let Some(o) = &l.g.online else { return };
    if o.room.players.is_empty() {
        // On the way in.
        p.node(Node { align_items: AlignItems::Center, width: px(520.0), ..column(18.0) }, (), |p| {
            p.text(o.status(), 27.0, INK);
            p.lines("Finding a room by its code can take up to a minute the first time.", 17.0, SOFT, 420.0);
            p.press(Act::Leave, "Never mind", DIM);
        });
        return;
    }
    match o.room.phase {
        Phase::Score => score(p, l),
        Phase::Final => podium(p, l),
        _ => seats(p, l),
    }
}

/// Before a match: who is here, what will be played, and what is being said.
fn seats(p: &mut Pen, l: &mut Look) {
    let g = l.g;
    let Some(o) = &g.online else { return };
    let host = o.is_host();
    let room = &o.room;
    p.node(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, width: px(1120.0), ..default() }, (), |p| {
        p.text(if host { "Your room".to_string() } else { format!("{}'s room", room.players.first().map_or("Their", |p| p.name.as_str())) }, 32.0, INK);
        if let Some(code) = o.code().filter(|c| !c.starts_with("127.")) {
            p.row(10.0, |p| {
                p.text("Code", 18.0, SOFT);
                p.node(Node { border_radius: BorderRadius::all(px(8.0)), padding: pad(16.0, 6.0), ..default() }, BackgroundColor(Color::WHITE), |p| { p.text(code, 30.0, INK); });
                p.press(Act::CopyCode, "Copy", YELLOW);
            });
        }
        p.press(Act::Back, "Leave", DIM);
    });
    p.node(Node { column_gap: px(24.0), align_items: AlignItems::Stretch, ..default() }, (), |p| {
        p.node(Node { width: px(540.0), ..column(6.0) }, (), |p| {
            for q in &room.players { seat(p, q, q.id == o.me, host) }
            for i in room.players.len()..MOST {
                p.node(Node { border_radius: BorderRadius::all(px(8.0)), height: px(55.0), padding: pad(12.0, 0.0), justify_content: JustifyContent::SpaceBetween, ..row(8.0) }, BackgroundColor(Color::srgb(0.94, 0.93, 0.89)), |p| {
                    p.text("Free seat", 17.0, SOFT);
                    if host && i == room.players.len() { p.press(Act::Robot, "Add a robot", DIM); }
                });
            }
        });
        p.node(Node { width: px(556.0), ..column(10.0) }, (), |p| {
            rules(p, g, host);
            line(p);
            talk(p, l, 150.0);
        });
    });
    p.node(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, width: px(1120.0), ..default() }, (), |p| {
        p.row(5.0, |p| for (i, c) in CHEERS.iter().enumerate() { p.press(Act::Cheer(i as u8), c, DIM); });
        p.press(Act::Go(Screen::Garage), "Blueprints", DIM);
        let ready = o.mine().is_some_and(|p| p.ready);
        let waiting = room.players.iter().filter(|p| p.id != HOST && !p.ready).count();
        let go = Node { width: px(280.0), height: px(58.0), ..default() };
        if host {
            p.row(14.0, |p| {
                p.text(match waiting { 0 => String::new(), 1 => "One is not ready".into(), n => format!("{n} are not ready") }, 17.0, SOFT);
                p.button(Act::StartMatch, go, GREEN, |p| { p.text("Start", 25.0, Color::WHITE); });
            });
        } else {
            p.button(Act::Ready, go, if ready { YELLOW } else { GREEN }, |p| { p.text(if ready { "Ready! ✓" } else { "I am ready" }, 24.0, if ready { INK } else { Color::WHITE }); });
        }
    });
}

fn seat(p: &mut Pen, q: &Player, me: bool, host: bool) {
    p.node(Node { border_radius: BorderRadius::all(px(8.0)), height: px(55.0), padding: pad(12.0, 0.0), justify_content: JustifyContent::SpaceBetween, ..row(8.0) }, BackgroundColor(if me { Color::srgb(1.0, 0.94, 0.72) } else { Color::WHITE }), |p| {
        p.row(12.0, |p| {
            brick(p, paint(q.paint), 32.0);
            p.text(q.name.as_str(), 21.0, INK);
            if q.id == HOST { p.text("host", 15.0, SOFT); }
            if q.robot() { p.text("robot", 15.0, SOFT); }
        });
        p.row(12.0, |p| {
            if q.ping > 0 { p.text(format!("{} ms", q.ping), 15.0, if q.ping > 200 { RED } else { SOFT }); }
            if q.id != HOST && !q.robot() { p.text(if q.ready { "✓ ready" } else { "not yet" }, 17.0, if q.ready { GREEN } else { SOFT }); }
            if host && !me { p.press(Act::Kick(q.id), if q.robot() { "Off" } else { "Send away" }, DIM); }
        });
    });
}

/// Name of the level the rules point at.
pub fn level_name(r: &Rules, homemade: Option<&str>) -> String {
    match r.level { 0 => "A surprise".into(), HOMEMADE => homemade.unwrap_or("Homemade").into(), n if crate::net::sport_of(n) != Sport::Cross => levels::number(n as usize).name.to_string(), n => format!("{n}. {}", levels::number(n as usize).name) }
}

fn rules(p: &mut Pen, g: &Game, host: bool) {
    let Some(o) = &g.online else { return };
    let r = &o.room.rules;
    let yes = |b: bool| if b { "Yes" } else { "No" }.to_string();
    let sport = r.kind.sport();
    let battle = sport != Sport::Cross;
    let mut rows = vec![
        (0, "Game", r.kind.name().into()), (1, "Level", level_name(r, o.room.homemade.as_deref())), (2, "Rounds", r.rounds.to_string()), (3, "Time to build", clock(r.build_time as f32)),
        (4, match sport { Sport::Cross => "Time to drive", Sport::Battle => "Time to fight", _ => "Time to play" }, clock(r.drive_time as f32)), (5, "Every part allowed", yes(r.all_parts || r.level == HOMEMADE)), (6, "Machines can bump", yes(r.bump || r.kind == Match::Together)),
    ];
    // In a battle they always do, and nothing is held back.
    if battle { rows.truncate(5) }
    if sport == Sport::Laps { rows.push((7, "Laps", r.laps.to_string())) }
    for (i, name, value) in rows {
        p.node(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, height: px(38.0), ..default() }, (), |p| {
            p.text(name, 18.0, INK);
            p.row(6.0, |p| {
                if host && i == 1 { p.press(Act::Go(Screen::Levels), "Choose", YELLOW); }
                if host { p.press(Act::Rule(i, -1), "←", DIM); }
                p.node(Node { width: px(210.0), justify_content: JustifyContent::Center, ..default() }, (), |p| { p.text(value, 18.0, INK); });
                if host { p.press(Act::Rule(i, 1), "→", DIM); }
            });
        });
    }
    p.lines(r.kind.blurb(), 16.0, SOFT, 540.0);
}

/// What was said lately, and a button to say something.
fn talk(p: &mut Pen, l: &mut Look, high: f32) {
    let Some(o) = &l.g.online else { return };
    p.node(Node { height: px(high), justify_content: JustifyContent::FlexEnd, overflow: Overflow::clip(), ..column(4.0) }, (), |p| {
        if o.talk.is_empty() { p.text("Nobody has said anything yet.", 16.0, SOFT); }
        for (who, c, what, _) in o.talk.iter().rev().take(6).rev() {
            p.node(Node { flex_shrink: 0.0, ..row(7.0) }, (), |p| {
                brick(p, paint(*c), 17.0);
                if !who.is_empty() { p.text(who.as_str(), 16.0, INK); }
                p.lines(what.as_str(), 16.0, SOFT, 430.0);
            });
        }
    });
    p.press(Act::Type(Field::Chat), "Say something  (Enter)", Color::WHITE);
}

fn result(q: &Player, kind: Match) -> String {
    let battle = kind == Match::Battle;
    if q.machine.is_none() { return "sat it out".into() }
    match kind {
        Match::Prix => return q.time.map_or_else(|| format!("{:.0} studs round", q.reach), |t| format!("{t:.2} s")),
        Match::Gold => return format!("{} gold studs", q.points),
        Match::Hill => return format!("{} s on top", q.points),
        Match::Football => return format!("{} goals", q.points),
        Match::Sumo => return if q.time.is_some() { "still on the table".into() } else { "pushed off".into() },
        _ => {}
    }
    if battle { return if q.machine.is_none() { "sat it out".into() } else if q.left > 0 { format!("{}% left, {} damage", q.left, q.dealt) } else { format!("lasted {:.0} s, {} damage", q.lasted, q.dealt) } }
    match (q.time, q.machine) { (Some(t), _) => format!("{t:.1} s"), (None, Some(_)) => format!("got {:.0} studs", q.reach.max(0.0)), _ => "sat it out".into() }
}

fn score(p: &mut Pen, l: &mut Look) {
    let g = l.g;
    let Some(o) = &g.online else { return };
    let room = &o.room;
    let mut round: Vec<&Player> = room.players.iter().collect();
    let battle = room.rules.kind == Match::Battle;
    round.sort_by(|a, b| (battle && b.time.is_some()).cmp(&(battle && a.time.is_some())).then(b.gained.cmp(&a.gained)).then(b.reach.total_cmp(&a.reach)));
    let head = match (room.rules.kind, room.won, round.first()) {
        (Match::Together, true, _) => "Everybody is across!".to_string(),
        (Match::Together, false, _) => "Not everybody made it".into(),
        (Match::Battle, _, Some(q)) if q.time.is_some() => format!("{} is the last one standing!", q.name),
        (Match::Battle, _, Some(q)) if q.left > 0 => format!("Time! {} is in the best shape", q.name),
        (Match::Battle, ..) => "Nobody is left".into(),
        (Match::Football, ..) => { let w: Vec<&str> = room.players.iter().filter(|p| p.time.is_some()).map(|p| p.name.as_str()).collect(); if w.is_empty() { "A draw".into() } else { format!("{} win!", w.join(" and ")) } }
        (Match::Prix, _, Some(q)) if q.time.is_none() => "Nobody got round in time".into(),
        (Match::Gold | Match::Hill | Match::Sumo, _, Some(q)) if q.time.is_none() => "Nobody wins this one".into(),
        (_, _, Some(q)) if q.time.is_some() => format!("{} wins the round!", q.name),
        _ => "Nobody made it across".into(),
    };
    p.node(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, width: px(820.0), ..default() }, (), |p| {
        p.text(head, 32.0, INK);
        p.text(format!("Round {} of {}", room.round, room.rules.rounds), 19.0, SOFT);
    });
    for (i, q) in round.iter().enumerate() {
        p.node(Node { border_radius: BorderRadius::all(px(8.0)), height: px(50.0), padding: pad(14.0, 0.0), justify_content: JustifyContent::SpaceBetween, width: px(820.0), ..row(8.0) }, BackgroundColor(if q.id == o.me { Color::srgb(1.0, 0.94, 0.72) } else { Color::WHITE }), |p| {
            p.row(12.0, |p| {
                p.text(format!("{}", i + 1), 24.0, SOFT).insert(Node { width: px(22.0), ..default() });
                brick(p, paint(q.paint), 32.0);
                p.text(q.name.as_str(), 21.0, INK);
            });
            p.row(26.0, |p| {
                if q.kills > 0 { p.text(if q.kills == 1 { "1 knockout".to_string() } else { format!("{} knockouts", q.kills) }, 18.0, RED); }
                p.text(result(q, room.rules.kind), 18.0, if q.time.is_some() { GREEN } else { SOFT });
                if q.parts > 0 && q.machine.is_some() { p.text(format!("{} parts", q.parts), 18.0, SOFT); }
                p.text(format!("+{}", q.gained), 22.0, if q.gained > 0 { GREEN } else { SOFT }).insert(Node { width: px(46.0), ..default() });
                p.text(format!("{}", q.score), 26.0, INK).insert(Node { width: px(46.0), ..default() });
            });
        });
    }
    p.node(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, width: px(820.0), ..default() }, (), |p| {
        p.row(5.0, |p| for (i, c) in CHEERS.iter().enumerate().skip(3) { p.press(Act::Cheer(i as u8), c, DIM); });
        p.row(12.0, |p| {
            p.text("Goes on in", 17.0, SOFT);
            p.text(clock(room.left), 17.0, SOFT).insert(Left);
            let ready = o.mine().is_some_and(|p| p.ready);
            p.press(Act::Ready, if ready { "Waiting for the others" } else if room.round >= room.rules.rounds { "To the final table" } else { "Next round" }, if ready { DIM } else { GREEN });
        });
    });
}

fn podium(p: &mut Pen, l: &mut Look) {
    let g = l.g;
    let Some(o) = &g.online else { return };
    let table = o.room.table();
    let team = o.room.rules.kind == Match::Together;
    let Some(first) = table.first() else { return };
    let head = if team { format!("Across together {} of {} times", first.wins, o.room.rules.rounds) } else if first.score == 0 { "No winner this time".into() } else { format!("{} wins!", first.name) };
    p.node(Node { align_items: AlignItems::Center, width: px(820.0), ..column(18.0) }, (), |p| {
        p.text(head, 42.0, INK);
        // Second, first, third, as on a real one.
        p.node(Node { align_items: AlignItems::FlexEnd, column_gap: px(10.0), height: px(290.0), ..default() }, (), |p| for (place, high) in [(1, 130.0), (0, 190.0), (2, 90.0)] {
            let Some(q) = table.get(place) else { continue };
            p.node(Node { align_items: AlignItems::Center, ..column(6.0) }, (), |p| {
                p.text(q.name.as_str(), 21.0, INK);
                brick(p, paint(q.paint), 44.0);
                p.node(Node { border_radius: BorderRadius::top(px(10.0)), width: px(190.0), height: px(high), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }, BackgroundColor(paint(q.paint)), |p| {
                    p.text((place + 1).to_string(), 46.0, Color::WHITE);
                    p.text(format!("{} points", q.score), 19.0, Color::WHITE);
                });
            });
        });
        if table.len() > 3 {
            p.node(Node { justify_content: JustifyContent::Center, ..wrap(18.0) }, (), |p| for (i, q) in table.iter().enumerate().skip(3) {
                p.row(7.0, |p| { p.text(format!("{}.", i + 1), 18.0, SOFT); brick(p, paint(q.paint), 22.0); p.text(format!("{}  {}", q.name, q.score), 18.0, INK); });
            });
        }
        p.row(10.0, |p| {
            p.press(Act::Cheer(5), CHEERS[5], DIM);
            if o.is_host() { p.press(Act::ToLobby, "Back to the seats", YELLOW); p.press(Act::StartMatch, "Once more!", GREEN); } else { p.text("The host decides what comes next.", 17.0, SOFT); }
            p.press(Act::Back, "Leave", DIM);
        });
    });
}

/// Along the top of the workbench while a round is being built for.
pub fn building(put: &mut Put, l: &mut Look) {
    let Some(o) = &l.g.online else { return };
    if o.room.phase != Phase::Build { return }
    let room = &o.room;
    let done = o.mine().is_some_and(|p| p.ready);
    put(Node { width: Val::Percent(100.0), top: px(84.0), justify_content: JustifyContent::Center, ..default() }, 2, &mut |p| {
        p.plate(padded(row(16.0), 18.0, 8.0), if room.left < 30.0 && !done { Color::srgb(1.0, 0.86, 0.80) } else { PLATE }, |p| {
            p.text(format!("Round {} of {}", room.round, room.rules.rounds), 18.0, SOFT);
            p.text(clock(room.left), 30.0, INK).insert((Left, Node { min_width: px(74.0), ..default() }));
            p.row(5.0, |p| for q in &room.players {
                p.node(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, width: px(30.0), ..default() }, (), |p| { brick(p, paint(q.paint), 24.0); p.text(if q.ready { "✓" } else { "·" }, 15.0, if q.ready { GREEN } else { SOFT }); });
            });
            if done { p.press(Act::Ready, "Handed in. Change it?", DIM); } else { p.press(Act::Ready, "Hand it in", GREEN); }
        });
    });
}

/// The seconds left, in whichever phase.
#[derive(Component)]
pub struct Left;

pub fn tick(g: Res<Game>, time: Res<Time>, mut left: Query<&mut Text, With<Left>>, mut smooth: Local<(f32, f32)>) {
    let Some(o) = &g.online else { return };
    // The host only tells once a second or so.
    if smooth.0 != o.room.left { *smooth = (o.room.left, o.room.left) } else { smooth.1 -= time.delta_secs() }
    let say = clock(smooth.1);
    for mut t in &mut left { if t.0 != say { t.0.clone_from(&say) } }
}

/// The last things said, over the driving and the building.
pub fn murmur(put: &mut Put, l: &mut Look, low: f32) {
    let Some(o) = &l.g.online else { return };
    let fresh: Vec<_> = o.talk.iter().filter(|t| t.3 < 6.0).collect();
    if fresh.is_empty() { return }
    put(Node { left: Val::Percent(36.0), bottom: px(low), ..default() }, 3, &mut |p| {
        p.node(column(5.0), (), |p| for (who, c, what, _) in fresh.iter().rev().take(4).rev() {
            p.node(Node { border_radius: BorderRadius::all(px(8.0)), padding: pad(12.0, 6.0), ..row(8.0) }, BackgroundColor(PLATE), |p| { brick(p, paint(*c), 20.0); if !who.is_empty() { p.text(who.as_str(), 17.0, INK); } p.lines(what.as_str(), 17.0, SOFT, 420.0); });
        });
    });
}

/// Choosing the level for a room out of all there are.
pub fn homemade(p: &mut Pen, l: &mut Look) {
    let g = l.g;
    p.press(Act::Surprise, "Surprise us: harder every round", DIM);
    if g.plans.is_empty() { p.lines("Levels you make yourself show up here too.", 16.0, SOFT, 330.0); return }
    p.text("Your own levels", 18.0, SOFT);
    let down = l.icons.down(7, 0);
    p.c.spawn((rolling(7, Node { width: px(330.0), max_height: px(190.0), ..column(4.0) }, down), Tab(0))).with_children(|c| {
        let mut p = Pen { c };
        for (i, q) in g.plans.iter().enumerate() { p.press(Act::Homemade(i), &q.name, lit(g.online.as_ref().is_some_and(|o| o.room.homemade.as_deref() == Some(q.name.as_str())))); }
    });
}
