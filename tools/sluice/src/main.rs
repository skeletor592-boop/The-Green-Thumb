//! Sluice by itself. (It is on the shelf of `opnix_zone` as well.)
//!
//! `sluice --help` lists what can be done without the window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use sluice::{
    cli::{self, Order},
    options::Options,
};

fn main() {
    match cli::read(std::env::args().skip(1)) {
        Order::Window { .. } => {
            // Files cannot be dropped onto windows of Wayland's own kind yet, onto those of X11 they
            // can, and every usual desktop has both.
            #[cfg(target_os = "linux")]
            if std::env::var_os("DISPLAY").is_some_and(|d| !d.is_empty()) && std::env::var_os("SLUICE_WAYLAND").is_none() {
                // SAFETY: nothing else runs yet, so nobody reads the environment meanwhile.
                unsafe { std::env::remove_var("WAYLAND_DISPLAY") };
            }
            sluice::run();
        }
        order => {
            oz_shell::frame::console();
            std::process::exit(cli::run(order, Options::load().setup()));
        }
    }
}
