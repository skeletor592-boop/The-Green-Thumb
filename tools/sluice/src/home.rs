//! The first screen: open a room, or go into one.

use crate::{
    act::Act,
    desk::{Desk, FieldId},
    draw::{Area, El, bold, col, el, hue, icon, row, space, text},
    engine::{disk, room::Phase},
    face::{self, icon as sign},
    kit::{Tone, big, button, called, dot, face_of, field, hint, ring},
    options::Options,
    plain,
};
use bevy::prelude::*;

pub fn screen(desk: &Desk, options: &Options) -> El {
    let page = col().full().tall().pad(if desk.is_wide() { 48.0 } else { 22.0 }, 24.0).gap(18.0).kid(top(desk, options));
    let waiting = matches!(desk.view.phase, Phase::Looking(_) | Phase::Connecting(_) | Phase::Knocking(_));
    let body = if waiting { looking(desk) } else { choices(desk, options) };
    page.kid(body).kid(foot(desk))
}

fn top(desk: &Desk, options: &Options) -> El {
    row()
        .full()
        .gap(14.0)
        .kid(mark(54.0))
        .kid(col().kid(bold("Sluice", 40.0, hue::INK)).maybe(desk.is_wide().then(|| text("Share files straight from your computer to your friends'.", 15.0, hue::SOFT))))
        .kid(space())
        .kid(me(desk, options))
        .kid(dot(desk, sign::TUNE, Act::Settings, Tone::Plain))
}

/// A gate with water running through under it.
pub fn mark(size: f32) -> El {
    let bar = |x: f32, y: f32, w: f32, h: f32, c: Color| el().at(Val::Px(x * size), Val::Px(y * size)).wide(w * size).high(h * size).round(h.min(w) * size * 0.5).back(c);
    el().wide(size)
        .high(size)
        .round(size * 0.26)
        .back(Color::srgb(0.07, 0.17, 0.24))
        .edge(hue::AQUA.with_alpha(0.35))
        .clip()
        .kid(bar(0.20, 0.17, 0.095, 0.62, hue::INK))
        .kid(bar(0.70, 0.17, 0.095, 0.62, hue::INK))
        .kid(bar(0.24, 0.25, 0.50, 0.24, hue::SOFT))
        .kid(bar(0.13, 0.60, 0.72, 0.085, hue::AQUA))
        .kid(bar(0.22, 0.74, 0.56, 0.085, hue::AQUA.with_alpha(0.65)))
}

fn me(desk: &Desk, options: &Options) -> El {
    let name = options.name();
    let e = row().gap(9.0).pad(8.0, 0.0).high(38.0).round(12.0).back(hue::PANEL).kid(face_of(&name, options.color, 24.0)).kid(bold(face::fit(&name, 15.0, true, 130.0), 15.0, hue::INK)).node(|n| n.padding.right = Val::Px(14.0));
    e.edge(if desk.lit(&Act::Settings) { hue::AQUA.with_alpha(0.4) } else { hue::EDGE })
}

fn card() -> El {
    col().round(20.0).pad(24.0, 22.0).gap(14.0).back(hue::PANEL).edge(hue::EDGE)
}

fn choices(desk: &Desk, options: &Options) -> El {
    let open = card()
        .kid(row().gap(10.0).kid(icon(sign::UP, 22.0, hue::AQUA)).kid(bold("Open a room", 22.0, hue::INK)))
        .kid(text("You get a short code to send to friends. Then drop in files, and they can have them. Dropping something onto this window works as well.", 15.0, hue::SOFT).wraps())
        .kid(space())
        .kid(big(desk, sign::PLUS, "Open a room", Act::OpenRoom, Tone::Main));
    let copied = desk.copied.as_ref().filter(|(_, code)| desk.view.code.as_ref() != Some(code));
    let join = card()
        .kid(row().gap(10.0).kid(icon(sign::DOWN, 22.0, hue::BLUE)).kid(bold("Join a friend", 22.0, hue::INK)))
        .kid(text("Type or paste the code you were sent.", 15.0, hue::SOFT).wraps())
        .kid(space())
        .maybe(copied.map(|(_, code)| button(desk, Some(sign::COPY), &format!("Join {}, which you copied", code.pretty()), Act::JoinCopied, Tone::Plain)))
        .kid(row().full().gap(10.0).kid(field(desk, FieldId::Join, "K7Q-4MZ-P2XA", 21.0, 0.0)).kid(button(desk, None, "Paste", Act::JoinPasted, Tone::Plain).high(52.0)).kid(button(desk, None, "Join", Act::Join, Tone::Main).high(52.0)));
    let wide = desk.is_wide();
    let tile = |e: El| if wide { e.grow().node(|n| n.min_height = Val::Px(232.0)) } else { e.full() };
    let doors = el().full().gap(18.0).node(|n| n.flex_direction = if wide { FlexDirection::Row } else { FlexDirection::Column }).kid(tile(open)).kid(tile(join));
    let near = list(
        "On this network",
        sign::NEAR,
        if options.nearby { "Rooms your friends have open here show up by themselves." } else { "Turned off in the settings." },
        desk.view.nearby.iter().take(6).map(|room| {
            let act = Act::Knock(room.address);
            let e = line(desk, &act).kid(icon(sign::PERSON, 17.0, hue::BLUE)).kid(bold(face::fit(&room.name, 15.0, true, 180.0), 15.0, hue::INK)).kid(text(plain::count(room.players as usize, "person", "people"), 13.5, hue::DIM)).kid(space()).kid(text("Knock", 14.0, if desk.lit(&act) { hue::AQUA } else { hue::SOFT }));
            e.act(act).key(room.host)
        }),
    );
    let now = disk::now();
    let recent = list(
        "Rooms from before",
        sign::CLOCK,
        "Rooms you were in are kept here, so the same code goes on working for the same friends.",
        options.recent.iter().take(6).enumerate().map(|(n, visit)| {
            let act = Act::Recent(visit.code.clone());
            let with = if visit.with.is_empty() { "nobody yet".into() } else { format!("with {}", visit.with) };
            row()
                .full()
                .gap(6.0)
                .key(n as u64 + 1)
                .kid(line(desk, &act).grow().kid(bold(visit.code.pretty(), 15.0, hue::INK)).kid(row().grow().clip().kid(text(face::fit(&with, 13.5, false, 190.0), 13.5, hue::DIM))).kid(text(plain::ago(visit.at, now), 13.0, hue::DIM)).act(act))
                .kid(dot(desk, sign::CLOSE, Act::ForgetRecent(visit.code.clone()), Tone::Quiet))
        }),
    );
    let lists = el().full().gap(18.0).node(|n| {
        n.flex_direction = if wide { FlexDirection::Row } else { FlexDirection::Column };
        n.align_items = if wide { AlignItems::FlexStart } else { AlignItems::Stretch };
    });
    let lists = if wide { lists.kid(near.grow()).kid(recent.grow()) } else { lists.kid(near).kid(recent) };
    col().full().grow().gap(18.0).pad(3.0, 3.0).scrolls(Area::Home).kid(doors).kid(lists)
}

fn line(desk: &Desk, act: &Act) -> El {
    ring(row().full().high(42.0).pad(13.0, 0.0).gap(10.0).round(11.0).back(if desk.lit(act) { hue::LIFTED } else { hue::RAISED }), desk, act, Color::NONE)
}

fn list(title: &str, which: char, empty: &str, rows: impl Iterator<Item = El>) -> El {
    let rows: Vec<El> = rows.collect();
    let none = rows.is_empty();
    col().gap(8.0).kid(row().gap(8.0).pad(6.0, 0.0).kid(icon(which, 16.0, hue::DIM)).kid(bold(title, 15.0, hue::SOFT))).kids(rows).maybe(none.then(|| el().full().pad(6.0, 0.0).kid(text(empty, 14.0, hue::DIM).wraps())))
}

fn looking(desk: &Desk) -> El {
    let (title, more) = match &desk.view.phase {
        Phase::Looking(s) if desk.again.is_some() => ("Looking for your friends".to_string(), if *s < 3 { "Is anyone still in that room?" } else { "Nobody so far. In a moment you open it again yourself." }),
        Phase::Looking(s) => ("Looking for the room".to_string(), if *s < 12 { "This takes a few seconds." } else { "Still looking. Is your friend in the room, and the code right?" }),
        Phase::Connecting(s) => ("Found it".to_string(), if *s < 8 { "Getting through to your friend." } else { "The routers in between are strict. Still trying." }),
        Phase::Knocking(None) => ("Knocking".to_string(), "Waiting for the door."),
        Phase::Knocking(Some(check)) => (format!("{check:04}"), "Your friend sees who knocks. They let you in if these are the digits they see, too."),
        _ => (String::new(), ""),
    };
    let code = desk.view.code.as_ref().map(|c| c.pretty());
    // Three drops, one after the other.
    let drops = row().gap(12.0).kids((0..3).map(|k| {
        let lit = (desk.clock * 1.6 - k as f32 * 0.28).fract() < 0.4;
        el().wide(14.0).high(14.0).round(7.0).back(if lit { hue::AQUA } else { hue::RAISED })
    }));
    let inner = card().gap(20.0).node(|n| {
        n.align_items = AlignItems::Center;
        n.width = Val::Px(520.0);
        n.padding = UiRect::axes(Val::Px(36.0), Val::Px(38.0));
    });
    el().full()
        .grow()
        .centre()
        .kid(inner.kid(drops).kid(bold(title, 30.0, hue::INK)).kid(text(more, 16.0, hue::SOFT).wraps().centre()).maybe(code.map(|c| text(c, 18.0, hue::DIM))).kid(button(desk, None, "Never mind", Act::Back, Tone::Plain).wide(180.0)))
}

fn foot(desk: &Desk) -> El {
    use GamepadButton as B;
    let shelf = oz_shell::launched();
    let hints = if desk.device.is_pad() {
        row().gap(16.0).kid(hint(called(desk, B::South, ""), "Choose")).kid(hint(called(desk, B::East, ""), "Back")).kid(hint(called(desk, B::Start, ""), "Settings"))
    } else {
        row().gap(16.0).kid(hint("Ctrl V", "Join with a copied code")).kid(hint("F1", "Help"))
    };
    row().full().gap(16.0).kid(button(desk, Some(sign::BACK), if shelf { "Back to all games" } else { "Quit" }, Act::Exit, Tone::Quiet)).kid(space()).kid(hints)
}
