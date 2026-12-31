//! Every Opnix Zone game in one program. See `opnix_zone::order` for the command line.

// Release builds on Windows open no console window behind the games.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // (The dedicated servers have a join code to show.)
    oz_shell::frame::console();
    std::process::exit(opnix_zone::run(std::env::args().skip(1)));
}
