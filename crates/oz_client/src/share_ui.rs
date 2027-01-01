//! Playing, sending and keeping what players made: the page of one game or map (PLAY, SEND,
//! COPY, KEEP, DELETE), the list of what friends sent, and codes from the clipboard. Every list
//! of games and maps opens the same page with MORE.

use crate::{
    ClientSet,
    clipboard,
    custom_ui::changes,
    fx::PlaySfx,
    forge::files::{self, Library, Source},
    hud::Notices,
    input::Controls,
    ui::{self, Act, ActEvent, FocusRequest, Order, Screen, UiDirty},
};
use bevy::{ecs::hierarchy::ChildSpawnerCommands, prelude::*};
use oz_core::synth::Sfx;
use oz_sim::{
    custom::Variant,
    forge::Forged,
    prelude::*,
    share::{Creation, Gift, ShareOrder},
    state::CustomOrder,
};

/// Gifts kept until the program closes.
const MOST: usize = 14;
/// Asking the host again when no answer came (seconds).
const ASK_AGAIN: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShareAct {
    /// The page of a saved game, a map of the list, something sent, or what is picked now.
    Game(u16),
    Map(u16),
    Sent(u16),
    Picked,
    /// Read a code from the clipboard.
    Paste,
    /// The list of what friends sent.
    Inbox,
    Play,
    Send,
    Copy,
    Keep,
    /// Asks once more.
    Delete,
}

/// Where the thing on the page came from.
#[derive(Clone, Debug, Default, PartialEq)]
enum From {
    #[default]
    Picked,
    Mine,
    ReadyMade,
    Friend(String),
    Code,
}

/// Something a friend sent, and whether it was opened.
#[derive(Clone, Debug)]
pub struct Letter {
    /// What was sent, and by whom.
    pub gift: Gift,
    /// Its page was opened: the list shows it grayed out.
    pub read: bool,
}

/// The page that is open, and what friends sent.
#[derive(Resource, Default)]
pub struct Sharing {
    what: Creation,
    from: From,
    /// Where BACK goes, and the button the cursor returns to.
    back: Option<(Screen, Act)>,
    inbox_back: Option<(Screen, Act)>,
    /// What friends sent, the newest first.
    pub sent: Vec<Letter>,
    /// What the last press did, shown on the page and on the lists.
    pub note: String,
    sure: bool,
    /// Waiting for the host to send all of what is picked; when to ask again.
    asking: Option<f32>,
}

impl Sharing {
    fn open(&mut self, what: Creation, from: From, screen: &mut Screen, opener: ShareAct) {
        self.what = what;
        self.from = from;
        self.sure = false;
        self.asking = None;
        self.note.clear();
        self.back = Some((std::mem::replace(screen, Screen::Share), Act::Share(opener)));
    }

    /// How many of them were not opened yet.
    pub fn fresh(&self) -> usize {
        self.sent.iter().filter(|letter| !letter.read).count()
    }

    /// The button to the list of gifts, on every screen that has one.
    pub fn inbox_label(&self) -> String {
        match (self.fresh(), self.sent.len()) {
            (0, n) => format!("SENT BY FRIENDS  ({n})"),
            (new, _) => format!("SENT BY FRIENDS  ({new} NEW)"),
        }
    }
}

pub struct ShareUiPlugin;

impl Plugin for ShareUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sharing>()
            // After the lists' own handlers: the Back that closes this page is not theirs too.
            .add_systems(Update, actions.in_set(ClientSet::Input).after(crate::custom_ui::actions).after(crate::forge::menus::actions).before(crate::input::DrivePlayer))
            .add_systems(Update, receive.before(crate::menu::BuildScreens).in_set(ClientSet::Present))
            .add_systems(Update, remember_game.in_set(ClientSet::Present).run_if(in_state(MatchPhase::Active)))
            .add_systems(Update, (build_page, build_inbox).in_set(crate::menu::BuildScreens).in_set(ClientSet::Present).after(ui::clear_screen).before(ui::finish_rebuild));
    }
}

/// The lobby's game or the map being built. A guest in the lobby only knows the map's name.
fn picked(rules: Option<&Rules>, state: Option<&MatchState>, forged: Option<&Forged>) -> Creation {
    if let Some(forged) = forged {
        return Creation::map(forged.map.clone());
    }
    rules.zip(state).map(|(rules, state)| Creation::of(state.selected_rules(rules))).unwrap_or_default()
}

#[allow(clippy::too_many_arguments)]
fn actions(
    mut events: MessageReader<ActEvent>,
    mut screen: ResMut<Screen>,
    mut sharing: ResMut<Sharing>,
    mut library: ResMut<Library>,
    mut dirty: ResMut<UiDirty>,
    mut request: ResMut<FocusRequest>,
    (rules, state, forged): (Option<Res<Rules>>, Option<Res<MatchState>>, Option<Res<Forged>>),
    (role, time): (Res<NetRole>, Res<Time<Real>>),
    local: Query<&Player, With<LocalPlayer>>,
    observer: Option<Res<LocalObserver>>,
    mut orders: MessageWriter<CommandEvent>,
) {
    let me = local.single().ok().map(|p| p.id).or_else(|| observer.as_ref().map(|o| o.0.id));
    let mut send = |command: PlayerCommand| {
        if let Some(player) = me {
            orders.write(CommandEvent { player, command });
        }
    };
    for ActEvent(act) in events.read() {
        let act = match act {
            Act::Back if *screen == Screen::Share => {
                if let Some((to, opener)) = sharing.back.take() {
                    *screen = to;
                    request.0 = Some(opener);
                } else {
                    *screen = if me.is_some() { Screen::Lobby } else { Screen::Main };
                }
                sharing.note.clear();
                dirty.0 = true;
                continue;
            }
            Act::Back if *screen == Screen::Inbox => {
                if let Some((to, opener)) = sharing.inbox_back.take() {
                    *screen = to;
                    request.0 = Some(opener);
                } else {
                    *screen = if me.is_some() { Screen::Lobby } else { Screen::Main };
                }
                dirty.0 = true;
                continue;
            }
            Act::Go(_) => {
                sharing.note.clear();
                continue;
            }
            Act::Share(act) => *act,
            _ => continue,
        };
        dirty.0 = true;
        let sure = std::mem::take(&mut sharing.sure);
        match act {
            ShareAct::Game(i) => {
                if let Some(what) = library.games.get(i as usize).cloned() {
                    sharing.open(what, From::Mine, &mut screen, act);
                }
            }
            ShareAct::Map(i) => {
                if let Some(saved) = library.maps.get(i as usize).cloned() {
                    let from = if saved.from == Source::Starter { From::ReadyMade } else { From::Mine };
                    sharing.open(Creation::map(saved.map), from, &mut screen, act);
                }
            }
            ShareAct::Sent(i) => {
                if let Some(letter) = sharing.sent.get_mut(i as usize) {
                    letter.read = true;
                    let gift = letter.gift.clone();
                    sharing.open(gift.what, From::Friend(gift.from), &mut screen, act);
                }
            }
            ShareAct::Picked => {
                let what = picked(rules.as_deref(), state.as_deref(), forged.as_deref());
                let partly = *role == NetRole::Client && forged.is_none() && what.map.is_some();
                sharing.open(what, From::Picked, &mut screen, act);
                sharing.asking = partly.then_some(0.0);
            }
            ShareAct::Paste => match clipboard::paste_all().map(|text| Creation::from_pasted(&text)) {
                Some(Some(what)) => sharing.open(what, From::Code, &mut screen, act),
                Some(None) => sharing.note = "WHAT YOU COPIED IS NO CODE OF A GAME OR MAP. COPY ALL OF IT, FROM  OZG1.  TO THE LAST DOT.".into(),
                None => sharing.note = "NOTHING IS COPIED. COPY THE CODE YOUR FRIEND SENT, THEN PRESS THIS AGAIN.".into(),
            },
            ShareAct::Inbox => {
                if *screen != Screen::Inbox {
                    sharing.inbox_back = Some((std::mem::replace(&mut screen, Screen::Inbox), Act::Share(act)));
                }
            }
            ShareAct::Play => {
                send(PlayerCommand::Custom(CustomOrder::Bring(sharing.what.clone())));
                *screen = Screen::Lobby;
                request.0 = Some(Act::Go(Screen::Games));
            }
            ShareAct::Send => {
                send(PlayerCommand::Share(ShareOrder::Send(sharing.what.clone())));
                sharing.note = "SENT. EVERYONE HERE, AND WHOEVER JOINS LATER, FINDS IT UNDER CUSTOM GAMES.".into();
            }
            ShareAct::Copy => {
                sharing.note = if clipboard::copy(&sharing.what.code()) { "COPIED. PASTE IT TO A FRIEND IN ANY CHAT; THEY COPY IT AND PRESS PASTE A CODE." } else { "THIS COMPUTER HAS NO CLIPBOARD TO COPY TO." }.into();
            }
            ShareAct::Keep => {
                sharing.note = match library.keep(&sharing.what) {
                    Ok(name) => {
                        sharing.from = From::Mine;
                        // (DELETE comes up where KEEP was: the cursor does not stay there.)
                        request.0 = Some(Act::Share(ShareAct::Copy));
                        format!("KEPT AS {name}. IT IS YOURS TO PLAY AND CHANGE NOW.")
                    }
                    Err(error) => format!("COULD NOT KEEP IT: {error}").to_uppercase(),
                };
            }
            ShareAct::Delete if sure => {
                let title = sharing.what.title();
                if let Some(game) = &sharing.what.game {
                    library.delete_game(&game.name);
                } else if let Some(map) = &sharing.what.map {
                    library.delete_map(&map.name);
                }
                if let Some((to, _)) = sharing.back.take() {
                    *screen = to;
                }
                sharing.note = format!("{title} IS DELETED.");
            }
            ShareAct::Delete => sharing.sure = true,
        }
    }
    if let Some(at) = sharing.asking
        && *screen == Screen::Share
        && time.elapsed_secs() >= at
    {
        sharing.asking = Some(time.elapsed_secs() + ASK_AGAIN);
        send(PlayerCommand::Share(ShareOrder::Ask));
    }
}

/// What came in: a gift goes on the list, an answer onto the page that waits for it.
fn receive(mut gifts: MessageReader<Gift>, mut sharing: ResMut<Sharing>, screen: Res<Screen>, focused: Res<ui::Focused>, mut request: ResMut<FocusRequest>, mut dirty: ResMut<UiDirty>, mut notices: ResMut<Notices>, mut sounds: MessageWriter<PlaySfx>) {
    for gift in gifts.read() {
        if gift.asked {
            if sharing.asking.take().is_some() {
                sharing.what = gift.what.clone();
            }
        } else if !sharing.sent.iter().any(|old| old.gift.what == gift.what) {
            notices.push(format!("{} SENT YOU {}", gift.from, gift.what.title()));
            sounds.write(PlaySfx::new(Sfx::UiAccept, None));
            sharing.sent.insert(0, Letter { gift: gift.clone(), read: false });
            sharing.sent.truncate(MOST);
        }
        if matches!(*screen, Screen::Share | Screen::Inbox | Screen::Lobby | Screen::Games | Screen::Maps(_) | Screen::Site) {
            dirty.0 = true;
            if request.0.is_none() {
                // (The newest is on top: whoever stands in the list stays on the same line.)
                request.0 = match focused.0.clone() {
                    Some(Act::Share(ShareAct::Sent(i))) if !gift.asked => Some(Act::Share(ShareAct::Sent(i + 1))),
                    other => other,
                };
            }
        }
    }
}

/// The custom game last hosted or played alone, its map with it, is there again the next time.
fn remember_game(rules: Res<Rules>, state: Res<MatchState>, role: Res<NetRole>, mut last: Local<Option<(Variant, Option<std::sync::Arc<oz_core::forge::ForgeMap>>)>>) {
    let now = state.selected_rules(&rules);
    let Some(game) = now.custom.as_ref().filter(|_| *role != NetRole::Client && !now.forging) else { return };
    let same = last.as_ref().is_some_and(|(g, m)| g == game && match (m, &now.forge) {
        (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    });
    if !same {
        files::keep_game(&Creation::of(now));
        *last = Some((game.clone(), now.forge.clone()));
    }
}

fn head(root: &mut ChildSpawnerCommands, text: String, note: String) {
    root.spawn(Node { position_type: PositionType::Absolute, top: Val::Px(14.0), left: Val::Px(24.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }).with_children(|top| {
        ui::label(top, text, 30.0, ui::TEXT);
        ui::label(top, note, 14.0, ui::ACCENT);
    });
}

fn panel(left: f32, width: f32) -> impl Bundle {
    (
        Node { position_type: PositionType::Absolute, top: Val::Px(84.0), left: Val::Px(left), width: Val::Px(width), flex_direction: FlexDirection::Column, row_gap: Val::Px(5.0), padding: UiRect::all(Val::Px(12.0)), ..default() },
        BackgroundColor(Color::srgba(0.02, 0.04, 0.06, 0.82)),
    )
}

fn foot(root: &mut ChildSpawnerCommands, controls: &Controls, does: &str) {
    let hint = if controls.gamepad { format!("({}) {does}    ({}) BACK", controls.menu_pad(GamepadButton::South), controls.menu_pad(GamepadButton::East)) } else { format!("CLICK OR ENTER: {does}    ESC OR RIGHT CLICK: BACK") };
    root.spawn(Node { position_type: PositionType::Absolute, bottom: Val::Px(10.0), left: Val::Px(24.0), ..default() }).with_children(|line| ui::label(line, hint, 13.0, ui::TEXT));
}

#[allow(clippy::too_many_arguments)]
fn build_page(mut commands: Commands, dirty: Res<UiDirty>, screen: Res<Screen>, sharing: Res<Sharing>, library: Res<Library>, controls: Res<Controls>, link: Res<NetLink>, role: Res<NetRole>, rules: Option<Res<Rules>>, state: Option<Res<MatchState>>) {
    let (Screen::Share, true) = (&*screen, dirty.0) else { return };
    let mut order = Order::default();
    let order = &mut order;
    let full = Val::Percent(100.0);
    let what = &sharing.what;
    let from = match &sharing.from {
        From::Picked => "WHAT IS PICKED NOW".into(),
        From::Mine => "YOURS".into(),
        From::ReadyMade => "COMES WITH THE GAME".into(),
        From::Friend(name) => format!("SENT BY {name}"),
        From::Code => "FROM THE CODE YOU PASTED".into(),
    };
    let waiting = sharing.asking.is_some();
    let lobby = rules.as_ref().filter(|r| !r.forging && r.lobby_all_modes).is_some();
    let locked = *role == NetRole::Client && rules.as_deref().zip(state.as_deref()).is_some_and(|(r, s)| s.selected_rules(r).host_picks);
    let online = !matches!(*link, NetLink::None);
    ui::root(&mut commands, 0.6).with_children(|root| {
        head(root, what.title(), format!("{}  -  {from}", what.kind()));
        root.spawn(panel(24.0, 520.0)).with_children(|list| {
            let mut item = |list: &mut ChildSpawnerCommands, text: &str, act: Act| ui::slim(list, order, text, act, None, false, full);
            if waiting {
                ui::label(list, "GETTING ALL OF IT FROM THE HOST...", 15.0, ui::WARN);
            } else {
                if lobby && sharing.from != From::Picked {
                    if locked {
                        ui::label(list, "THE HOST PICKS THE GAME HERE. SEND IT, AND THEY CAN PLAY IT.", 14.0, ui::WARN);
                    } else {
                        item(list, "PLAY THIS WITH EVERYONE HERE", Act::Share(ShareAct::Play));
                    }
                }
                if online && (sharing.from != From::Picked || !lobby) {
                    item(list, "SEND IT TO EVERYONE HERE", Act::Share(ShareAct::Send));
                }
                item(list, "COPY IT AS A CODE", Act::Share(ShareAct::Copy));
                let mine = library.has(what);
                if !mine && sharing.from != From::ReadyMade {
                    item(list, "KEEP IT", Act::Share(ShareAct::Keep));
                }
                if mine && sharing.from == From::Mine {
                    item(list, if sharing.sure { "PRESS AGAIN TO DELETE IT" } else { "DELETE" }, Act::Share(ShareAct::Delete));
                }
            }
            item(list, "BACK", Act::Back);
            if !sharing.note.is_empty() {
                ui::label(list, sharing.note.clone(), 14.0, ui::GOOD);
            }
            ui::label(list, "A CODE IS TEXT: SEND IT IN ANY CHAT, EVEN WHEN NOBODY IS PLAYING.", 13.0, ui::DIM);
        });
        root.spawn(panel(568.0, 688.0)).with_children(|side| {
            if let Some(game) = &what.game {
                ui::label(side, format!("GAME   {}", game.game.title()), 18.0, ui::TEXT);
                ui::label(side, game.game.blurb(), 14.0, ui::ACCENT);
                let changed = game.changes();
                ui::label(side, if changed.is_empty() { "RULES AS THEY COME." } else { "CHANGED RULES" }, 14.0, ui::DIM);
                for some in changed.chunks(2).take(8) {
                    ui::label(side, some.join("      "), 15.0, ui::GOOD);
                }
                if changed.len() > 16 {
                    ui::label(side, format!("AND {} MORE", changed.len() - 16), 15.0, ui::GOOD);
                }
            }
            if let Some(map) = &what.map {
                ui::label(side, format!("MAP    {}", map.name), 18.0, ui::TEXT);
                ui::label(side, if waiting { format!("BUILT ON {}", map.recipe.layout.title()) } else { format!("{} OBJECTS   BUILT ON {}", map.objects.len(), map.recipe.layout.title()) }, 14.0, ui::ACCENT);
            }
            if what.is_empty() {
                ui::label(side, "NOTHING OF YOUR OWN IS PICKED: NO CUSTOM GAME AND NO FORGED MAP.", 14.0, ui::DIM);
            }
        });
        foot(root, &controls, "CHOOSE");
    });
}

fn build_inbox(mut commands: Commands, dirty: Res<UiDirty>, screen: Res<Screen>, sharing: Res<Sharing>, controls: Res<Controls>) {
    let (Screen::Inbox, true) = (&*screen, dirty.0) else { return };
    let mut order = Order::default();
    let order = &mut order;
    let full = Val::Percent(100.0);
    ui::root(&mut commands, 0.6).with_children(|root| {
        head(root, "SENT BY FRIENDS".into(), "OPEN ONE TO PLAY IT OR KEEP IT. WHAT YOU DO NOT KEEP IS GONE WHEN YOU CLOSE THE GAME.".into());
        root.spawn(panel(24.0, 1000.0)).with_children(|list| {
            for (i, Letter { gift, read }) in sharing.sent.iter().enumerate() {
                let rules = gift.what.game.as_ref().map(|g| format!("   {}", changes(g, 1))).unwrap_or_default();
                let line = format!("{}   -   {} FROM {}{rules}", gift.what.title(), gift.what.kind(), gift.from);
                let act = Act::Share(ShareAct::Sent(i as u16));
                // (The word as well as the color: gray alone is easy to miss.)
                if *read {
                    ui::slim_read(list, order, line, act, full);
                } else {
                    ui::slim(list, order, format!("NEW   {line}"), act, None, false, full);
                }
            }
            if sharing.sent.is_empty() {
                ui::label(list, "NOTHING YET. A FRIEND OPENS MORE BESIDE A GAME OR MAP OF THEIRS AND SENDS IT.", 15.0, ui::DIM);
            }
            ui::slim(list, order, "BACK", Act::Back, None, false, full);
        });
        foot(root, &controls, "OPEN");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_was_not_opened_counts_as_new() {
        let letter = |read| Letter { gift: Gift { from: "ADA".into(), what: Creation::default(), asked: false }, read };
        let mut sharing = Sharing { sent: vec![letter(false), letter(true)], ..Default::default() };
        assert_eq!(sharing.fresh(), 1);
        assert_eq!(sharing.inbox_label(), "SENT BY FRIENDS  (1 NEW)");
        sharing.sent[0].read = true;
        assert_eq!(sharing.inbox_label(), "SENT BY FRIENDS  (2)");
    }
}
