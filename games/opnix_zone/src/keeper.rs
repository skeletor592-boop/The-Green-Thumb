//! Watches over the program with the window, and opens it again should a game crash.

use crate::{
    games::GAMES,
    order::{SHELF, STOPPED, game_named},
};
use std::{
    env, fs,
    path::Path,
    process::{Command, ExitStatus},
};

pub fn keep() -> i32 {
    // The shelf and the games write here which of them has the window.
    let note = env::temp_dir().join(format!("opnix-zone-{}.txt", std::process::id()));
    let code = watch(&note);
    let _ = fs::remove_file(&note);
    code
}

fn watch(note: &Path) -> i32 {
    let mut stopped: Option<usize> = None;
    loop {
        let _ = fs::remove_file(note);
        let status = match start(stopped, note) {
            Ok(status) => status,
            Err(error) => {
                eprintln!("Could not start: {error}");
                return 1;
            }
        };
        if status.success() {
            return 0;
        }
        stopped = playing(&fs::read_to_string(note).unwrap_or_default());
        let Some(game) = stopped else {
            eprintln!("The game shelf stopped ({status}). A game can also be started directly:\n\n{}", crate::order::help());
            return 1;
        };
        eprintln!("{} stopped ({status}).", GAMES[game].title);
    }
}

/// The game in the note; none while the shelf itself had the window.
fn playing(note: &str) -> Option<usize> {
    game_named(note).filter(|_| !note.is_empty())
}

/// Runs this same program as the shelf until it is done.
fn start(stopped: Option<usize>, note: &Path) -> std::io::Result<ExitStatus> {
    let mut program = Command::new(env::current_exe()?);
    program.arg(SHELF).env(oz_shell::frame::NOTE, note);
    if let Some(game) = stopped {
        program.args([STOPPED, GAMES[game].id]);
    }
    program.status()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_note_says_which_game_stopped_and_the_shelf_is_none() {
        for (i, game) in GAMES.iter().enumerate() {
            assert_eq!(playing(game.id), Some(i));
        }
        assert_eq!(playing(""), None);
        assert_eq!(playing("half a no"), None);
    }
}
