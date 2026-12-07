//! Jewel Thief binary entry point.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    jewel_thief_lib::run()
}
