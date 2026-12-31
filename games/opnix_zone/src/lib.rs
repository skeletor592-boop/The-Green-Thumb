//! Opnix Zone: every game in one program, and the shelf to pick them from.
//!
//! The program is several things depending on how it is called ([`order`]). Without arguments
//! it starts *itself* again as the shelf and waits ([`keeper`]). The shelf and every game picked
//! there run one after the other in that one process and in one window (`oz_shell`). Should a
//! game crash, the one that waits opens the shelf again and says what stopped.
//!
//! A new game is one entry in [`games::GAMES`].

pub mod games;
pub mod keeper;
pub mod keeping;
pub mod menu;
pub mod order;
pub mod props;
pub mod shelf;
#[cfg(feature = "audio")]
pub mod sound;

use games::GAMES;
use order::Order;

/// Does what the command line asks and returns the exit code.
pub fn run(args: impl Iterator<Item = String>) -> i32 {
    match order::read(args) {
        Order::Keep => keeper::keep(),
        Order::Shelf { stopped } => {
            shelf::run(stopped);
            0
        }
        Order::Play(game) => {
            (GAMES[game].play)();
            0
        }
        Order::Serve(game) => match GAMES[game].serve {
            Some(serve) => {
                serve();
                0
            }
            None => {
                eprintln!("{} has no dedicated server: rooms are hosted from inside the game.", GAMES[game].title);
                2
            }
        },
        Order::Help => {
            println!("{}", order::help());
            0
        }
        Order::Unknown(what) => {
            eprintln!("There is no game called \"{what}\".\n\n{}", order::help());
            2
        }
    }
}
