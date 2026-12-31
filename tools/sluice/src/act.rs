//! Everything that can be pressed, and what happens then.

use crate::{
    browse::Browser,
    clip,
    desk::{Desk, FieldId, Over, Question},
    engine::{
        disk,
        room::{Cmd, Phase, State, Target},
        trust::Code,
        words::{FileId, PeerId},
    },
    options::{Options, Order},
    outside,
    sound::Fx,
};
use bevy::prelude::*;
use std::{net::SocketAddr, path::PathBuf};

/// Names a thing to press; also how the cursor remembers where it is.
#[derive(Component, Clone, Debug, PartialEq)]
pub enum Act {
    /// Only something to point at.
    Rest(u32),
    Field(FieldId),
    /// Empties a field.
    Clear(FieldId),
    Back,
    Settings,
    Help,
    /// Out of Sluice, to the shelf or for good.
    Exit,

    // At home.
    OpenRoom,
    Join,
    /// Whatever code is in the clipboard.
    JoinCopied,
    JoinPasted,
    Knock(SocketAddr),
    Recent(Code),
    ForgetRecent(Code),

    // In a room.
    CopyCode,
    CopyInvite,
    Lock,
    LeaveRoom,
    AddFiles,
    GetAll,
    PauseAll,
    Sort,
    ClearDone,
    /// What a file's row does when it is pressed, whatever that is now.
    File(FileId),
    Get(FileId),
    Pause(FileId),
    Cancel(FileId),
    Open(FileId),
    Folder(FileId),
    Unshare(FileId),
    Hide(FileId),
    Details(FileId),
    Heart(u128),
    Person(PeerId),
    Nudge(PeerId),
    /// From now on what is shared goes only to this one; none: to everyone.
    ShareWith(Option<PeerId>),
    /// The same for what is said.
    TalkTo(Option<PeerId>),
    Send,
    CopyLine(u64),
    Link(String),
    Side(bool),
    Door(u64, bool),

    // In a window over the others.
    Yes(Box<Act>),
    /// The nth setting, one less or more.
    Step(usize, i32),
    Color(u8),
    ChooseFolder,
    Place(PathBuf),
    /// The nth thing in the folder on show.
    Entry(usize),
    Mark(usize),
    MarkAll,
    Hidden,
    Parent,
    Use,
    Key(char),
    Shift,
    Symbols,
    Erase,
    PasteHere,
    KeysDone,
    Dismiss(u64),
}

/// The number something is loved by.
pub fn heart_of(id: FileId) -> u128 {
    u128::from_le_bytes(id.0)
}

/// Settings that go up and down, in the order they are shown.
pub const SETTINGS: usize = 13;

pub fn step(options: &mut Options, n: usize, by: i32) {
    fn turn<T: PartialEq + Copy>(all: &[T], now: T, by: i32) -> T {
        let at = all.iter().position(|v| *v == now).unwrap_or(0) as i32;
        all[(at + by).rem_euclid(all.len() as i32) as usize]
    }
    let slide = |v: f32| ((v * 10.0).round() + by as f32).clamp(0.0, 10.0) / 10.0;
    match n {
        0 => options.auto = turn(&Options::AUTO, options.auto, by),
        1 => options.upload = turn(&Options::UPLOAD, options.upload, by),
        2 => options.nearby ^= true,
        3 => options.lookup ^= true,
        4 => options.sound ^= true,
        5 => options.shared.volume = slide(options.shared.volume),
        6 => options.rumble = slide(options.rumble),
        7 => options.zoom = turn(&Options::ZOOM, options.zoom, by),
        8 => options.calm ^= true,
        9 => options.shared.fullscreen ^= true,
        10 => options.shared.vsync ^= true,
        11 => options.order = turn(&Order::ALL, options.order, by),
        _ => {}
    }
}

/// Does it. Everything that can be done goes through here, whichever device asked.
pub fn perform(act: &Act, desk: &mut Desk, options: &mut Options) {
    let tell = |desk: &Desk, cmd: Cmd| {
        if let Some(engine) = &desk.engine {
            engine.tell(cmd);
        }
    };
    let card = |desk: &Desk, id: FileId| desk.view.cards.iter().find(|c| c.offer.id == id).cloned();
    match act {
        Act::Rest(_) => {}
        Act::Field(id) => {
            desk.typing = Some(*id);
            if desk.device.is_pad() {
                desk.over(Over::Keys(*id));
            }
            desk.hear(Fx::Move);
        }
        Act::Clear(id) => {
            desk.field(*id).clear();
            desk.typing = Some(*id);
            desk.hear(Fx::Back);
        }
        Act::Back => back(desk),
        Act::Settings => {
            if !desk.overs.iter().any(|o| matches!(o, Over::Settings)) {
                desk.field(FieldId::Name).set(&options.shared.name);
                desk.over(Over::Settings);
            }
        }
        Act::Help => {
            if !desk.overs.iter().any(|o| matches!(o, Over::Help)) {
                desk.over(Over::Help);
            }
        }
        Act::Exit => {
            let busy = desk.busy();
            if busy > 0 && !desk.sure {
                desk.ask("Leave now?", format!("{} still on the way. What is unfinished goes on next time.", crate::plain::count(busy, "file is", "files are")), "Leave", Act::Exit);
            } else {
                desk.exit = true;
                desk.hear(Fx::Back);
            }
        }

        Act::OpenRoom => {
            tell(desk, Cmd::Open(None));
            desk.hear(Fx::Press);
        }
        Act::Join | Act::JoinPasted | Act::JoinCopied => {
            let text = match act {
                Act::Join => desk.field(FieldId::Join).text.clone(),
                Act::JoinCopied => desk.copied.clone().map(|t| t.0).unwrap_or_default(),
                _ => clip::text().unwrap_or_default(),
            };
            if let Some(target) = Target::read(&text) {
                desk.field(FieldId::Join).set(&target.code.pretty());
                join(desk, target);
            } else if text.trim().is_empty() {
                desk.typing = Some(FieldId::Join);
                if desk.device.is_pad() {
                    desk.over(Over::Keys(FieldId::Join));
                }
            } else {
                desk.toast(Fx::Deny, "That is not a room's code. They look like K7Q-4MZ-P2XA.");
            }
        }
        Act::Knock(at) => {
            tell(desk, Cmd::Knock(*at));
            desk.hear(Fx::Knock);
        }
        Act::Recent(code) => {
            // If friends are still there we find them, and if not they will find us.
            desk.again = Some(code.clone());
            join(desk, Target { code: code.clone(), addrs: Vec::new() });
        }
        Act::ForgetRecent(code) => {
            options.recent.retain(|v| v.code != *code);
            desk.hear(Fx::Back);
        }

        Act::CopyCode => {
            if let Some(code) = desk.view.code.clone() {
                desk.copy(&code.pretty(), "Code copied. Send it to a friend.");
            }
        }
        Act::CopyInvite => match (desk.view.invite.clone(), desk.view.code.clone()) {
            (Some(invite), _) => desk.copy(&format!("Join my room in Sluice: {invite}"), "Invite copied. It has the code and the way to you in it."),
            (None, Some(code)) => desk.copy(&code.pretty(), "Code copied. Send it to a friend."),
            _ => {}
        },
        Act::Lock => {
            let on = !desk.view.locked;
            tell(desk, Cmd::Lock(on));
            desk.toast(Fx::Press, if on { "Locked: nobody new gets in, even with the code." } else { "Unlocked: the code works again." });
        }
        Act::LeaveRoom => {
            let busy = desk.busy();
            let alone = desk.view.people.len() < 2;
            let mine = desk.view.cards.iter().any(|c| c.state == State::Mine);
            if (busy > 0 || mine && !alone) && !desk.sure {
                let what = if busy > 0 { "Something is still on the way. It goes on when you come back." } else { "Friends can then no longer download what only you have." };
                desk.ask("Leave the room?", what, "Leave", Act::LeaveRoom);
            } else {
                tell(desk, Cmd::Leave);
                desk.hear(Fx::Back);
            }
        }
        Act::AddFiles => {
            desk.over(Over::Browse(Browser::to_share()));
        }
        Act::GetAll => {
            tell(desk, Cmd::GetAll);
            desk.hear(Fx::Get);
        }
        Act::PauseAll => {
            let all: Vec<FileId> = desk.view.cards.iter().filter(|c| matches!(c.state, State::Getting(_) | State::Waiting(_))).map(|c| c.offer.id).collect();
            all.into_iter().for_each(|id| tell(desk, Cmd::Pause(id)));
            desk.hear(Fx::Back);
        }
        Act::Sort => {
            step(options, 11, 1);
            desk.hear(Fx::Move);
        }
        Act::ClearDone => {
            let all: Vec<FileId> = desk.view.cards.iter().filter(|c| matches!(c.state, State::Done(_))).map(|c| c.offer.id).collect();
            all.into_iter().for_each(|id| tell(desk, Cmd::Hide(id)));
            desk.hear(Fx::Back);
        }
        Act::File(id) => {
            let Some(card) = card(desk, *id) else { return };
            let next = match card.state {
                State::Mine => Act::Details(*id),
                State::New | State::Paused(_) | State::Failed(_) => Act::Get(*id),
                State::Getting(_) | State::Waiting(_) => Act::Pause(*id),
                State::Done(_) => Act::Open(*id),
            };
            perform(&next, desk, options);
        }
        Act::Get(id) => {
            tell(desk, Cmd::Get(*id));
            desk.hear(Fx::Get);
        }
        Act::Pause(id) => {
            tell(desk, Cmd::Pause(*id));
            desk.hear(Fx::Back);
        }
        Act::Cancel(id) => {
            tell(desk, Cmd::Cancel(*id));
            desk.hear(Fx::Erase);
        }
        Act::Open(id) => {
            if let Some(place) = card(desk, *id).and_then(|c| c.place) {
                // A friend's program is never started from here: that must be a choice of its own.
                if disk::is_program(&place) {
                    let shown = outside::show(&place);
                    desk.toast(Fx::Press, if shown { "This is a program. Start it from its folder, if you trust it." } else { "This is a program. It is in your download folder." });
                } else if outside::open(&place) {
                    desk.hear(Fx::Press);
                } else {
                    desk.toast(Fx::Deny, format!("It is here: {}", place.display()));
                }
            }
        }
        Act::Folder(id) => {
            if let Some(place) = card(desk, *id).and_then(|c| c.place) {
                if outside::show(&place) {
                    desk.hear(Fx::Press);
                } else {
                    desk.toast(Fx::Deny, format!("It is here: {}", place.display()));
                }
            }
        }
        Act::Unshare(id) => {
            tell(desk, Cmd::Unshare(*id));
            desk.close_details(*id);
            desk.hear(Fx::Erase);
        }
        Act::Hide(id) => {
            tell(desk, Cmd::Hide(*id));
            desk.close_details(*id);
            desk.hear(Fx::Back);
        }
        Act::Details(id) => desk.over(Over::File(*id)),
        Act::Heart(on) => {
            let loved = desk.view.hearts.get(on).is_some_and(|h| h.1);
            tell(desk, Cmd::Heart(*on));
            desk.hear(if loved { Fx::Back } else { Fx::Heart });
        }
        Act::Person(id) => {
            if desk.view.people.first().is_some_and(|me| me.id == *id) {
                perform(&Act::Settings, desk, options);
            } else {
                desk.over(Over::Person(*id));
            }
        }
        Act::Nudge(id) => {
            tell(desk, Cmd::Nudge(*id));
            desk.close();
            desk.toast(Fx::Nudge, format!("Nudged {}.", desk.name_of(*id)));
        }
        Act::ShareWith(to) => {
            desk.share_with = *to;
            desk.close();
            if to.is_some() {
                perform(&Act::AddFiles, desk, options);
            }
        }
        Act::TalkTo(to) => {
            desk.talk_to = *to;
            desk.close();
            desk.side = true;
            if to.is_some() {
                perform(&Act::Field(FieldId::Chat), desk, options);
            }
        }
        Act::Send => {
            let text = desk.field(FieldId::Chat).text.trim().to_string();
            if !text.is_empty() {
                tell(desk, Cmd::Chat(text, desk.talk_to));
                desk.field(FieldId::Chat).clear();
                desk.hear(Fx::Sent);
            }
        }
        Act::CopyLine(id) => {
            if let Some(text) = desk.view.chat.iter().find(|l| l.id == *id).map(|l| l.text.clone()) {
                desk.copy(&text, "Copied.");
            }
        }
        Act::Link(link) => {
            if desk.sure {
                if !outside::browse(link) {
                    desk.copy(link, "Link copied.");
                }
            } else {
                desk.ask("Open this link?", link.clone(), "Open", act.clone());
            }
        }
        Act::Side(chat) => {
            desk.side = *chat;
            desk.hear(Fx::Move);
        }
        Act::Door(id, yes) => {
            tell(desk, Cmd::Door(*id, *yes));
            desk.hear(if *yes { Fx::Joined } else { Fx::Back });
        }

        Act::Yes(next) => {
            desk.close();
            desk.sure = true;
            perform(next, desk, options);
            desk.sure = false;
        }
        Act::Step(n, by) => {
            step(options, *n, *by);
            desk.hear(Fx::Move);
        }
        Act::Color(n) => {
            options.color = *n;
            desk.hear(Fx::Move);
        }
        Act::ChooseFolder => desk.over(Over::Browse(Browser::to_choose(&options.downloads))),
        Act::Place(path) => {
            if let Some(b) = desk.browser() {
                b.go(path);
                desk.hear(Fx::Press);
            }
        }
        Act::Entry(n) => {
            let Some(b) = desk.browser() else { return };
            let Some(entry) = b.shown().get(*n).map(|e| (*e).clone()) else { return };
            if entry.folder {
                b.go(&entry.path);
            } else {
                b.mark(&entry.path);
            }
            desk.hear(Fx::Move);
        }
        Act::Mark(n) => {
            let Some(b) = desk.browser() else { return };
            if let Some(entry) = b.shown().get(*n).map(|e| (*e).clone()) {
                b.mark(&entry.path);
            }
            desk.hear(Fx::Move);
        }
        Act::MarkAll => {
            if let Some(b) = desk.browser() {
                b.mark_all();
            }
            desk.hear(Fx::Move);
        }
        Act::Hidden => {
            if let Some(b) = desk.browser() {
                b.hidden ^= true;
                b.read();
            }
            desk.hear(Fx::Move);
        }
        Act::Parent => {
            if let Some(b) = desk.browser() {
                b.up();
            }
            desk.hear(Fx::Back);
        }
        Act::Use => {
            let Some(b) = desk.browser() else { return };
            let (choosing, here, marked) = (b.choosing, b.here.clone(), b.marked.clone());
            if choosing {
                if disk::writable(&here) {
                    options.downloads = here;
                    desk.close();
                    desk.hear(Fx::Press);
                } else {
                    desk.toast(Fx::Deny, "Nothing can be saved in that folder.");
                }
            } else if !marked.is_empty() {
                desk.close();
                share(desk, marked);
            }
        }
        Act::Key(c) => {
            let shift = std::mem::take(&mut desk.shift);
            if let Some(field) = desk.keys_field() {
                let c = if shift { c.to_uppercase().next().unwrap_or(*c) } else { *c };
                desk.field(field).insert(&c.to_string());
                desk.touched(field);
            }
            desk.hear(Fx::Key);
        }
        Act::Shift => desk.shift ^= true,
        Act::Symbols => desk.symbols ^= true,
        Act::Erase => {
            if let Some(field) = desk.keys_field() {
                desk.field(field).erase();
            }
            desk.hear(Fx::Key);
        }
        Act::PasteHere => {
            if let (Some(field), Some(text)) = (desk.keys_field(), clip::text()) {
                desk.field(field).insert(&text);
            }
            desk.hear(Fx::Key);
        }
        Act::KeysDone => {
            let field = desk.keys_field();
            desk.close();
            desk.typing = None;
            match field {
                Some(FieldId::Chat) => perform(&Act::Send, desk, options),
                Some(FieldId::Join) => perform(&Act::Join, desk, options),
                _ => {}
            }
        }
        Act::Dismiss(id) => desk.toasts.retain(|t| t.id != *id),
    }
}

fn join(desk: &mut Desk, target: Target) {
    if desk.view.code.as_ref() == Some(&target.code) && desk.view.phase == Phase::In {
        desk.toast(Fx::Deny, "You are in that room.");
        return;
    }
    if let Some(engine) = &desk.engine {
        engine.tell(Cmd::Join(target));
    }
    desk.typing = None;
    desk.hear(Fx::Press);
}

/// Shares files, in a new room if there is none yet.
pub fn share(desk: &mut Desk, files: Vec<PathBuf>) {
    let Some(engine) = &desk.engine else { return };
    match desk.view.phase {
        Phase::In => {
            let to = desk.share_with.filter(|id| desk.view.people.iter().any(|p| p.id == *id));
            engine.tell(Cmd::Share(files, to));
            desk.hear(Fx::Drop);
        }
        Phase::Looking(_) | Phase::Connecting(_) | Phase::Knocking(_) => desk.later.extend(files),
        Phase::Out | Phase::Failed(_) => {
            desk.later.extend(files);
            engine.tell(Cmd::Open(None));
            desk.hear(Fx::Drop);
        }
    }
}

/// One step out of wherever we are.
pub fn back(desk: &mut Desk) {
    if desk.typing.take().is_some() && !matches!(desk.overs.last(), Some(Over::Keys(_))) && !desk.device.is_pad() {
        desk.hear(Fx::Back);
        return;
    }
    if let Some(Over::Browse(b)) = desk.overs.last_mut()
        && !b.search_empty()
    {
        b.search.clear();
        desk.hear(Fx::Back);
        return;
    }
    if !desk.overs.is_empty() {
        desk.close();
        desk.hear(Fx::Back);
        return;
    }
    match desk.view.phase {
        Phase::Looking(_) | Phase::Connecting(_) | Phase::Knocking(_) | Phase::Failed(_) => {
            if let Some(engine) = &desk.engine {
                engine.tell(Cmd::Leave);
            }
            desk.again = None;
            desk.hear(Fx::Back);
        }
        _ => {}
    }
}

/// A question, answered with yes or by going back.
pub fn question(title: &str, text: impl Into<String>, yes: &str, then: Act) -> Question {
    Question { title: title.into(), text: text.into(), yes: yes.into(), then }
}
