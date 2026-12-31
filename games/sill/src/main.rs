#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    sill::with_notes(sill::run);
}
