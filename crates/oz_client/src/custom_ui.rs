//! Custom games in the menus: picking a game (ready-made or saved) and the rules editor.
//! Both read `oz_sim::custom::OPTIONS`, so a new rule shows up here by itself. They are opened
//! from the lobby; the host changes the rules, guests read them.

use crate::{
    ClientSet,
    forge::files::Library,
    hud::Notices,
    input::Controls,
    naming::{NameEdit, Naming},
    share_ui::{ShareAct, Sharing},
    ui::{self, Act, ActEvent, FocusRequest, Order, Screen, UiDirty},
};
use bevy::prelude::*;
use oz_sim::{
    custom::{Game, OPTIONS, Opt, Tab, Variant, presets},
    prelude::*,
    share::Creation,
    state::CustomOrder,
};

/// Saved games shown on one page.
const SAVED: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CustomAct {
    /// Play this ready-made game.
    Preset(u8),
    /// Play this saved one.
    Saved(u16),
    /// Another game, with its rules as they come.
    Game(i8),
    Step(Opt, i8),
    Tab(u8),
    Reset,
    Save,
}

/// Where the two screens are.
#[derive(Resource, Default)]
pub struct Book {
    pub tab: usize,
    pub page: usize,
}

pub struct CustomUiPlugin;

impl Plugin for CustomUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Book>()
            .add_systems(Update, actions.in_set(ClientSet::Input).after(crate::menu::MenuActions).before(crate::input::DrivePlayer).before(crate::naming::NameActions).run_if(in_state(MatchPhase::Active)))
            .add_systems(Update, refresh.before(crate::menu::BuildScreens).in_set(ClientSet::Present).run_if(in_state(MatchPhase::Active)));
    }
}

/// The game's custom mode, or its Forge.
pub fn modes_at(modes: &Modes, forging: bool) -> Option<usize> {
    modes.0.iter().position(|m| {
        m.playable && {
            let rules = (m.rules)(0);
            if forging { rules.forging } else { rules.custom.is_some() && !rules.forging }
        }
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn actions(
    mut events: MessageReader<ActEvent>,
    mut screen: ResMut<Screen>,
    mut book: ResMut<Book>,
    mut library: ResMut<Library>,
    mut naming: ResMut<NameEdit>,
    mut notices: ResMut<Notices>,
    mut dirty: ResMut<UiDirty>,
    mut request: ResMut<FocusRequest>,
    (rules, state, role): (Res<Rules>, Res<MatchState>, Res<NetRole>),
    local: Query<&Player, With<LocalPlayer>>,
    observer: Option<Res<LocalObserver>>,
    mut orders: MessageWriter<CommandEvent>,
) {
    let Some(me) = local.single().ok().map(|p| p.id).or_else(|| observer.as_ref().map(|o| o.0.id)) else { return };
    let host = *role != NetRole::Client;
    let picked = state.selected_rules(&rules);
    let current = picked.custom.clone();
    let mut bring = Vec::new();
    let mut set = |variant: Variant| {
        orders.write(CommandEvent { player: me, command: PlayerCommand::Custom(CustomOrder::Variant(variant)) });
    };
    if let Some(name) = naming.finished(Naming::Variant)
        && let Some(current) = &current
    {
        let mut named = current.clone();
        named.name.clone_from(&name);
        // The forged map it is played on belongs to it: it comes back with the rules.
        let whole = Creation { game: Some(named.clone()), ..Creation::of(picked) };
        notices.push(match library.save_game(&whole) {
            Ok(()) => format!("SAVED AS {}", whole.title()),
            Err(error) => format!("COULD NOT SAVE: {error}").to_uppercase(),
        });
        set(named);
        dirty.0 = true;
    }
    for ActEvent(act) in events.read() {
        match act {
            Act::Back if matches!(*screen, Screen::Games | Screen::RuleBook) => {
                request.0 = Some(Act::Go(screen.clone()));
                *screen = Screen::Lobby;
            }
            Act::Go(Screen::Games) => {
                library.refresh();
                book.page = 0;
            }
            Act::Tab(step) if *screen == Screen::RuleBook => {
                book.tab = (book.tab as i32 + step).rem_euclid(Tab::ALL.len() as i32) as usize;
                request.0 = Some(Act::Custom(CustomAct::Tab(book.tab as u8)));
            }
            Act::Tab(step) if *screen == Screen::Games => {
                let pages = library.games.len().div_ceil(SAVED).max(1);
                book.page = (book.page as i32 + step).rem_euclid(pages as i32) as usize;
            }
            Act::Custom(CustomAct::Tab(tab)) => book.tab = *tab as usize % Tab::ALL.len(),
            // Anyone may pick, unless the host keeps that to themselves (and then says so).
            Act::Custom(act @ (CustomAct::Preset(_) | CustomAct::Saved(_))) => {
                let what = match act {
                    CustomAct::Preset(i) => presets().get(*i as usize).cloned().map(Creation::game),
                    CustomAct::Saved(i) => library.games.get(*i as usize).cloned(),
                    _ => None,
                };
                if let Some(what) = what {
                    bring.push(what);
                    request.0 = Some(Act::Go(Screen::Games));
                    *screen = Screen::Lobby;
                }
            }
            Act::Custom(act) if host => {
                match act {
                    CustomAct::Game(step) => {
                        let at = Game::ALL.iter().position(|g| current.as_ref().is_some_and(|c| c.game == *g)).unwrap_or(0) as i32;
                        set(Variant::of(Game::ALL[(at + *step as i32).rem_euclid(Game::ALL.len() as i32) as usize]));
                    }
                    CustomAct::Step(opt, step) => {
                        if let Some(mut variant) = current.clone() {
                            variant.step(*opt, *step);
                            set(variant);
                        }
                    }
                    CustomAct::Reset => {
                        if let Some(current) = &current {
                            set(Variant::of(current.game));
                        }
                    }
                    CustomAct::Save => {
                        let name = current.as_ref().map_or("", |c| &c.name);
                        naming.begin(Naming::Variant, name, &mut screen);
                    }
                    CustomAct::Tab(_) | CustomAct::Preset(_) | CustomAct::Saved(_) => {}
                }
            }
            _ => continue,
        }
        dirty.0 = true;
    }
    for what in bring {
        orders.write(CommandEvent { player: me, command: PlayerCommand::Custom(CustomOrder::Bring(what)) });
    }
}

/// Draws the screens again when the rules change under them.
fn refresh(screen: Res<Screen>, rules: Res<Rules>, state: Res<MatchState>, mut dirty: ResMut<UiDirty>, mut request: ResMut<FocusRequest>, focused: Res<ui::Focused>, mut last: Local<Option<Variant>>) {
    if !matches!(*screen, Screen::Games | Screen::RuleBook) {
        *last = None;
        return;
    }
    let now = &state.selected_rules(&rules).custom;
    if last.as_ref() != now.as_ref() {
        if last.is_some() {
            dirty.0 = true;
            if request.0.is_none() {
                request.0 = focused.0.clone();
            }
        }
        last.clone_from(now);
    }
}

/// The rules of a game in one line, the changed ones only.
pub fn changes(variant: &Variant, most: usize) -> String {
    let all = variant.changes();
    let more = all.len().saturating_sub(most);
    let mut out = all.into_iter().take(most).collect::<Vec<_>>().join("   ");
    if more > 0 {
        out += &format!("   AND {more} MORE");
    }
    if out.is_empty() { "AS IT COMES".into() } else { out }
}

fn column(left: Option<f32>, right: Option<f32>, top: f32, width: f32) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(top),
            left: left.map_or(Val::Auto, Val::Px),
            right: right.map_or(Val::Auto, Val::Px),
            width: Val::Px(width),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            padding: UiRect::all(Val::Px(12.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.04, 0.06, 0.82)),
    )
}

fn heading() -> Node {
    Node { position_type: PositionType::Absolute, top: Val::Px(14.0), left: Val::Px(24.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }
}

#[allow(clippy::too_many_arguments)]
pub fn build_games(mut commands: Commands, sharing: Res<Sharing>, role: Res<NetRole>, dirty: Res<UiDirty>, screen: Res<Screen>, book: Res<Book>, library: Res<Library>, controls: Res<Controls>, rules: Option<Res<Rules>>, state: Option<Res<MatchState>>, focused: Res<ui::Focused>, mut request: ResMut<FocusRequest>) {
    let (Screen::Games, true, Some(rules), Some(state)) = (&*screen, dirty.0, rules, state) else { return };
    let current = state.selected_rules(&rules).custom.clone().unwrap_or_default();
    let locked = *role == NetRole::Client && state.selected_rules(&rules).host_picks;
    let presets = presets();
    if request.0.is_none() && !matches!(focused.0, Some(Act::Custom(_) | Act::Share(_))) {
        request.0 = presets.iter().position(|p| *p == current).map(|i| Act::Custom(CustomAct::Preset(i as u8)));
    }
    let mut order = Order::default();
    let order = &mut order;
    ui::root(&mut commands, 0.55).with_children(|root| {
        root.spawn(heading()).with_children(|top| {
            ui::label(top, "CUSTOM GAMES", 30.0, ui::TEXT);
            let note = match (*role == NetRole::Client, locked) {
                (true, true) => "THE HOST PICKS HERE. SEND THEM ONE OF YOURS WITH MORE.",
                (true, false) => "PICK ONE AND EVERYONE HERE PLAYS IT. YOURS TOO.",
                _ => "PICK ONE, THEN CHANGE ANY RULE OF IT WITH RULES IN THE LOBBY.",
            };
            ui::label(top, note, 14.0, if locked { ui::WARN } else { ui::ACCENT });
        });
        root.spawn(column(Some(24.0), None, 84.0, 800.0)).with_children(|list| {
            ui::label(list, "READY-MADE", 14.0, ui::ACCENT);
            for (row, three) in presets.chunks(3).enumerate() {
                list.spawn(Node { column_gap: Val::Px(6.0), ..default() }).with_children(|line| {
                    for (col, variant) in three.iter().enumerate() {
                        let index = row * 3 + col;
                        ui::slim_at(line, order, variant.name.clone(), Act::Custom(CustomAct::Preset(index as u8)), None, *variant == current, Val::Px(254.0), Some(IVec2::new(col as i32, row as i32)));
                    }
                });
            }
        });
        root.spawn((Info, Node { position_type: PositionType::Absolute, bottom: Val::Px(40.0), left: Val::Px(24.0), width: Val::Px(1230.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), padding: UiRect::all(Val::Px(10.0)), min_height: Val::Px(76.0), ..default() }, BackgroundColor(Color::srgba(0.02, 0.04, 0.06, 0.82)))).with_children(|info| {
            info.spawn((InfoLine(0), Text::new(""), TextFont { font_size: FontSize::Px(17.0), ..default() }, TextColor(ui::TEXT)));
            info.spawn((InfoLine(1), Text::new(""), TextFont { font_size: FontSize::Px(14.0), ..default() }, TextColor(ui::ACCENT)));
        });
        root.spawn(column(None, Some(24.0), 84.0, 410.0)).with_children(|list| {
            let pages = library.games.len().div_ceil(SAVED).max(1);
            let page = book.page.min(pages - 1);
            ui::label(list, "YOURS", 14.0, ui::ACCENT);
            if library.games.is_empty() {
                ui::label(list, "NONE YET: CHANGE THE RULES OF A GAME AND SAVE IT, OR PASTE A FRIEND'S CODE.", 14.0, ui::DIM);
            }
            for (i, saved) in library.games.iter().enumerate().skip(page * SAVED).take(SAVED) {
                let Some(variant) = &saved.game else { continue };
                let name = if saved.map.is_some() { format!("{} + MAP", variant.name) } else { variant.name.clone() };
                let row = (i - page * SAVED) as i32;
                list.spawn(Node { column_gap: Val::Px(6.0), ..default() }).with_children(|line| {
                    ui::slim_at(line, order, name, Act::Custom(CustomAct::Saved(i as u16)), None, *variant == current, Val::Px(276.0), Some(IVec2::new(3, row)));
                    ui::slim_at(line, order, "MORE", Act::Share(ShareAct::Game(i as u16)), None, false, Val::Px(100.0), Some(IVec2::new(4, row)));
                });
            }
            // (No gaps in the grid: down from a short list has to lead here, not over to the left.)
            let mut row = library.games.len().saturating_sub(page * SAVED).min(SAVED) as i32;
            if pages > 1 {
                ui::slim_at(list, order, format!("PAGE   <  {} OF {pages}  >", page + 1), Act::Tab(1), Some(Act::Tab(-1)), false, Val::Percent(100.0), Some(IVec2::new(3, row)));
                row += 1;
            }
            let mut item = |text: String, act: Act, row: i32| ui::slim_at(list, order, text, act, None, false, Val::Percent(100.0), Some(IVec2::new(3, row)));
            item(sharing.inbox_label(), Act::Share(ShareAct::Inbox), row);
            item("PASTE A CODE".into(), Act::Share(ShareAct::Paste), row + 1);
            let picked = state.selected_rules(&rules);
            if picked.custom.is_some() || picked.forge.is_some() {
                item("KEEP OR SHARE WHAT IS PICKED".into(), Act::Share(ShareAct::Picked), row + 2);
            }
            item("BACK".into(), Act::Back, row + 3);
            if !sharing.note.is_empty() {
                ui::label(list, sharing.note.clone(), 13.0, ui::WARN);
            }
        });
        root.spawn(Node { position_type: PositionType::Absolute, bottom: Val::Px(10.0), left: Val::Px(24.0), ..default() }).with_children(|line| {
            let hint = if controls.gamepad { format!("({}) PLAY IT    ({}) BACK", controls.menu_pad(GamepadButton::South), controls.menu_pad(GamepadButton::East)) } else { "CLICK OR ENTER: PLAY IT    ESC OR RIGHT CLICK: BACK".into() };
            ui::label(line, hint, 13.0, ui::DIM);
        });
    });
}

#[derive(Component)]
pub struct Info;

#[derive(Component)]
pub struct InfoLine(u8);

/// What the thing under the cursor is: the game's rules, or what a rule does.
pub fn explain(rules: Option<Res<Rules>>, state: Option<Res<MatchState>>, screen: Res<Screen>, focused: Res<ui::Focused>, library: Res<Library>, mut lines: Query<(&InfoLine, &mut Text)>) {
    if !matches!(*screen, Screen::Games | Screen::RuleBook) {
        return;
    }
    let say = |variant: &Variant| (format!("{}   -   {}", variant.game.title(), variant.game.blurb()), changes(variant, 7));
    let (first, second) = match &focused.0 {
        Some(Act::Custom(CustomAct::Preset(i))) => presets().get(*i as usize).map(say).unwrap_or_default(),
        Some(Act::Custom(CustomAct::Saved(i)) | Act::Share(ShareAct::Game(i))) => library.games.get(*i as usize).and_then(|c| Some((c.game.as_ref()?, c.map.as_ref()))).map(|(game, map)| {
            let (first, second) = say(game);
            (first, map.map_or(second.clone(), |m| format!("ON THE FORGED MAP {}   {second}", m.name)))
        }).unwrap_or_default(),
        Some(Act::Share(ShareAct::Paste)) => ("COPIED A FRIEND'S CODE FROM A CHAT? THIS OPENS THE GAME OR MAP IN IT.".into(), String::new()),
        Some(Act::Share(ShareAct::Inbox)) => ("GAMES AND MAPS THE OTHERS SENT YOU.".into(), String::new()),
        Some(Act::Share(ShareAct::Picked)) => ("SAVE A COPY OF THE GAME AND MAP IN THE LOBBY NOW, OR COPY THEM AS A CODE.".into(), String::new()),
        Some(Act::Custom(CustomAct::Step(opt, _))) => {
            let def = &OPTIONS[*opt as usize];
            (def.help.to_uppercase(), format!("{}   AS IT COMES: {}", def.name, def.values[def.default as usize].0))
        }
        Some(Act::Custom(CustomAct::Reset)) => ("EVERY RULE BACK TO HOW THE GAME COMES.".into(), String::new()),
        Some(Act::Custom(CustomAct::Save)) => ("KEEP THESE RULES UNDER A NAME, TO PLAY THEM AGAIN.".into(), "A FORGED MAP THAT IS PICKED IS SAVED WITH THEM.".to_string()),
        _ => rules.zip(state).and_then(|(rules, state)| state.selected_rules(&rules).custom.as_ref().map(|v| (v.game.blurb().to_string(), "GREEN: CHANGED FROM HOW THE GAME COMES.".to_string()))).unwrap_or_default(),
    };
    for (line, mut text) in &mut lines {
        let wanted = if line.0 == 0 { &first } else { &second };
        if text.0 != *wanted {
            text.0.clone_from(wanted);
        }
    }
}

pub fn build_rules(mut commands: Commands, dirty: Res<UiDirty>, screen: Res<Screen>, book: Res<Book>, role: Res<NetRole>, controls: Res<Controls>, rules: Option<Res<Rules>>, state: Option<Res<MatchState>>) {
    let (Screen::RuleBook, true, Some(rules), Some(state)) = (&*screen, dirty.0, rules, state) else { return };
    let host = *role != NetRole::Client;
    let variant = state.selected_rules(&rules).custom.clone().unwrap_or_default();
    let tab = Tab::ALL[book.tab % Tab::ALL.len()];
    let mut order = Order::default();
    let order = &mut order;
    let wide = Val::Px(560.0);
    ui::root(&mut commands, 0.55).with_children(|root| {
        root.spawn(heading()).with_children(|top| {
            ui::label(top, if host { "RULES" } else { "RULES  (THE HOST CHANGES THESE)" }, 30.0, ui::TEXT);
            ui::label(top, variant.name.clone(), 14.0, ui::ACCENT);
        });
        root.spawn(column(Some(24.0), None, 84.0, 588.0)).with_children(|list| {
            if host {
                ui::slim_at(list, order, format!("{:<20}<  {}  >", "GAME", variant.game.title()), Act::Custom(CustomAct::Game(1)), Some(Act::Custom(CustomAct::Game(-1))), false, wide, Some(IVec2::new(0, 0)));
            } else {
                ui::label(list, format!("GAME   {}", variant.game.title()), 18.0, ui::TEXT);
            }
            list.spawn(Node { column_gap: Val::Px(6.0), margin: UiRect::vertical(Val::Px(4.0)), ..default() }).with_children(|tabs| {
                for (i, one) in Tab::ALL.into_iter().enumerate() {
                    ui::slim_at(tabs, order, one.title(), Act::Custom(CustomAct::Tab(i as u8)), None, one == tab, Val::Px(135.5), Some(IVec2::new(i as i32, 1)));
                }
            });
            let mut row = 2;
            for def in OPTIONS.iter().filter(|d| d.tab == tab && d.shown(&variant)) {
                let text = format!("{:<20}<  {}  >", def.name, variant.label(def.opt));
                if host {
                    // What was changed stands out.
                    ui::slim_at(list, order, text, Act::Custom(CustomAct::Step(def.opt, 1)), Some(Act::Custom(CustomAct::Step(def.opt, -1))), !variant.is_default(def.opt), wide, Some(IVec2::new(0, row)));
                } else {
                    ui::label(list, format!("{:<20}{}", def.name, variant.label(def.opt)), 17.0, if variant.is_default(def.opt) { ui::DIM } else { ui::GOOD });
                }
                row += 1;
            }
            if row == 2 {
                ui::label(list, "THIS GAME HAS NO RULES OF THIS KIND.", 15.0, ui::DIM);
            }
        });
        root.spawn(column(None, Some(24.0), 84.0, 560.0)).with_children(|side| {
            side.spawn((Info, Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), min_height: Val::Px(84.0), ..default() })).with_children(|info| {
                info.spawn((InfoLine(0), Text::new(""), TextFont { font_size: FontSize::Px(17.0), ..default() }, TextColor(ui::TEXT)));
                info.spawn((InfoLine(1), Text::new(""), TextFont { font_size: FontSize::Px(14.0), ..default() }, TextColor(ui::DIM)));
            });
            ui::label(side, "CHANGED", 14.0, ui::ACCENT);
            let changed = variant.changes();
            if changed.is_empty() {
                ui::label(side, "NOTHING: THE GAME AS IT COMES.", 15.0, ui::DIM);
            }
            let more = changed.len().saturating_sub(10);
            for line in changed.into_iter().take(10) {
                ui::label(side, line, 15.0, ui::GOOD);
            }
            if more > 0 {
                ui::label(side, format!("AND {more} MORE"), 15.0, ui::GOOD);
            }
            let full = Val::Percent(100.0);
            if host {
                ui::slim_at(side, order, "SAVE THESE RULES", Act::Custom(CustomAct::Save), None, false, full, Some(IVec2::new(4, 2)));
                ui::slim_at(side, order, "ALL RULES AS THEY COME", Act::Custom(CustomAct::Reset), None, false, full, Some(IVec2::new(4, 3)));
            }
            ui::slim_at(side, order, "BACK TO THE LOBBY", Act::Back, None, false, full, Some(IVec2::new(4, 4)));
        });
        root.spawn(Node { position_type: PositionType::Absolute, bottom: Val::Px(10.0), left: Val::Px(24.0), ..default() }).with_children(|line| {
            let hint = if controls.gamepad {
                format!("({}) ON A RULE, THEN LEFT / RIGHT    ({} / {}) OTHER PAGES    ({}) BACK", controls.menu_pad(GamepadButton::South), controls.menu_pad(GamepadButton::LeftTrigger), controls.menu_pad(GamepadButton::RightTrigger), controls.menu_pad(GamepadButton::East))
            } else {
                "CLICK  <  >  OR USE THE WHEEL OVER A RULE    PAGE UP / PAGE DOWN: OTHER PAGES    ESC OR RIGHT CLICK: BACK".into()
            };
            ui::label(line, hint, 13.0, ui::DIM);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_of_rules_fits_a_720_line_screen() {
        for game in Game::ALL {
            for tab in Tab::ALL {
                let rows = OPTIONS.iter().filter(|d| d.tab == tab && d.shown(&Variant::of(game))).count();
                assert!(rows <= 13, "{game:?} {tab:?}: {rows}");
            }
        }
        for def in OPTIONS {
            assert!(def.name.len() < 20, "{} runs into its value", def.name);
            assert!(def.values.iter().all(|(label, _)| label.len() <= 18), "{}", def.name);
        }
    }

    #[test]
    fn a_long_list_of_changes_is_cut_short() {
        let mut variant = Variant::of(Game::Flag);
        assert_eq!(changes(&variant, 3), "AS IT COMES");
        for opt in [Opt::Health, Opt::Speed, Opt::Gravity, Opt::Jump] {
            variant.step(opt, 1);
        }
        assert!(changes(&variant, 3).ends_with("AND 1 MORE"));
    }
}
