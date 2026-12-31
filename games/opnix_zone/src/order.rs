//! The command line.
//!
//! ```text
//! opnix_zone                            the shelf with every game
//! opnix_zone iron_town [OPTIONS]        straight into a game, with that game's own options
//! opnix_zone iron_town server [OPTIONS] its dedicated server, if it has one
//! ```

use crate::games::GAMES;

/// How [`crate::keeper`] asks for the shelf's window; players have no use for it.
pub const SHELF: &str = "--shelf";
/// After [`SHELF`]: this game ended badly.
pub const STOPPED: &str = "--stopped";

#[derive(Debug, PartialEq, Eq)]
pub enum Order {
    Keep,
    Shelf { stopped: Option<usize> },
    Play(usize),
    Serve(usize),
    Help,
    Unknown(String),
}

/// `Iron Town`, `iron-town` and `irontown` are all `iron_town`.
pub fn game_named(name: &str) -> Option<usize> {
    let plain = |s: &str| s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
    GAMES.iter().position(|game| plain(game.id) == plain(name))
}

pub fn read(mut args: impl Iterator<Item = String>) -> Order {
    let Some(first) = args.next() else { return Order::Keep };
    match first.as_str() {
        "--help" | "-h" | "help" => Order::Help,
        SHELF => Order::Shelf { stopped: args.next().filter(|a| a == STOPPED).and_then(|_| args.next()).and_then(|name| game_named(&name)) },
        name => match game_named(name) {
            Some(game) if args.next().is_some_and(|a| a == "server") => Order::Serve(game),
            Some(game) => Order::Play(game),
            None => Order::Unknown(first),
        },
    }
}

pub fn help() -> String {
    let mut text = String::from("opnix_zone                          pick a game\nopnix_zone GAME [OPTIONS]           start one directly\nopnix_zone GAME server [OPTIONS]    run its dedicated server\n\nGAME is one of:");
    for game in GAMES {
        text += &format!("\n  {:<14}{}{}", game.id, game.blurb, if game.serve.is_some() { " (has a server)" } else { "" });
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(line: &str) -> Order {
        read(line.split_whitespace().map(String::from))
    }

    #[test]
    fn the_command_line_reaches_every_game() {
        assert_eq!(order(""), Order::Keep);
        assert_eq!(order("--help"), Order::Help);
        for (i, game) in GAMES.iter().enumerate() {
            assert_eq!(order(game.id), Order::Play(i));
            assert_eq!(order(&format!("{} --solo --mode 2", game.id)), Order::Play(i));
            assert_eq!(order(&format!("{} server --port 9", game.id)), Order::Serve(i));
            assert_eq!(order(&format!("{SHELF} {STOPPED} {}", game.id)), Order::Shelf { stopped: Some(i) });
            assert!(help().contains(game.id));
        }
        assert_eq!(order("Iron-Town"), order("iron_town"));
        assert_eq!(order(SHELF), Order::Shelf { stopped: None });
        assert_eq!(order("chess"), Order::Unknown("chess".into()));
    }
}
