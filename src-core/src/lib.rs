#![forbid(unsafe_code)]
//! Compute core — all non-UI logic lives here.
//!
//! This crate knows nothing about Tauri, the webview, or any UI. That
//! separation is deliberate: it lets the logic be unit-tested, benchmarked,
//! or reused headless without a GUI. Grow the application by adding logic
//! (and its tests) here, then exposing it through a thin command in the
//! `src-tauri` shell.

pub mod board;
pub mod game;
pub mod generate;
pub mod matching;
pub mod moves;
pub mod resolve;
pub mod rng;
pub mod script;
pub mod specials;
pub mod tuning;

pub use board::{Board, COLS, Cell, Color, ROWS, Stone, StoneKind};
pub use game::{ActionError, GameState, Phase, Snapshot, Stats, SwapError, TipOff};
pub use matching::MatchGroup;
pub use resolve::{NoHooks, ResolveHooks, Totals};
pub use rng::GameRng;
pub use script::{ClearCause, FallMove, MoveScript, ReplayError, Step, Wave};
pub use tuning::Tuning;

/// Build the greeting shown by the sample UI.
pub fn greeting(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        "Hello from the Rust core!".to_string()
    } else {
        format!("Hello, {name}, from the Rust core!")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_by_name() {
        assert_eq!(greeting("world"), "Hello, world, from the Rust core!");
    }

    #[test]
    fn falls_back_when_the_name_is_blank() {
        assert_eq!(greeting("  "), "Hello from the Rust core!");
    }
}
