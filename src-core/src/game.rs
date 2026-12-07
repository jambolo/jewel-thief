//! Game state and snapshot types.

use crate::board::{Board, Cell};
use crate::generate::generate_board;
use crate::moves::{find_legal_move, is_legal_swap};
use crate::resolve::{NoHooks, resolve};
use crate::rng::GameRng;
use crate::script::{MoveScript, Step};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Playing,
    GameOver,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Counters {
    pub moves: u32,
    pub longest_chain: u32,
    pub stones_cleared: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub board: Board,
    pub phase: Phase,
    pub seed: u64,
    pub counters: Counters,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameState {
    board: Board,
    rng: GameRng,
    seed: u64,
    phase: Phase,
    counters: Counters,
}

impl GameState {
    pub fn new(seed: u64) -> GameState {
        let mut rng = GameRng::from_seed(seed);
        let board = generate_board(&mut rng);
        GameState {
            board,
            rng,
            seed,
            phase: Phase::Playing,
            counters: Counters::default(),
        }
    }

    pub fn swap(&mut self, a: Cell, b: Cell) -> Result<MoveScript, SwapError> {
        if self.phase != Phase::Playing {
            return Err(SwapError::NotPlaying);
        }
        if !a.in_bounds() || !b.in_bounds() {
            return Err(SwapError::OutOfBounds);
        }
        if !a.is_adjacent(&b) {
            return Err(SwapError::NotAdjacent);
        }
        if !is_legal_swap(&self.board, a, b) {
            return Ok(MoveScript {
                lead: vec![Step::Swap { a, b }, Step::Revert { a, b }],
                waves: Vec::new(),
                tail: Vec::new(),
                snapshot: self.snapshot(),
            });
        }
        self.board.swap(a, b);
        let waves = resolve(&mut self.board, &mut self.rng, &mut NoHooks);
        let mut cleared: usize = 0;
        for wave in &waves {
            for step in &wave.steps {
                if let Step::Clear { cells } = step {
                    cleared = cleared.saturating_add(cells.len());
                }
            }
        }
        let chain = u32::try_from(waves.len()).unwrap_or(u32::MAX);
        let cleared = u32::try_from(cleared).unwrap_or(u32::MAX);
        self.counters.moves = self.counters.moves.saturating_add(1);
        self.counters.longest_chain = self.counters.longest_chain.max(chain);
        self.counters.stones_cleared = self.counters.stones_cleared.saturating_add(cleared);
        let mut tail = Vec::new();
        if find_legal_move(&self.board).is_none() {
            self.phase = Phase::GameOver;
            tail.push(Step::GameOver);
        }
        Ok(MoveScript {
            lead: vec![Step::Swap { a, b }],
            waves,
            tail,
            snapshot: self.snapshot(),
        })
    }

    pub fn find_legal_move(&self) -> Option<(Cell, Cell)> {
        find_legal_move(&self.board)
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            board: self.board,
            phase: self.phase,
            seed: self.seed,
            counters: self.counters,
        }
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn rng(&self) -> &GameRng {
        &self.rng
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn counters(&self) -> Counters {
        self.counters
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwapError {
    NotPlaying,
    OutOfBounds,
    NotAdjacent,
}

impl std::fmt::Display for SwapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SwapError::NotPlaying => write!(f, "game is not in play"),
            SwapError::OutOfBounds => write!(f, "cell is out of bounds"),
            SwapError::NotAdjacent => write!(f, "cells are not adjacent"),
        }
    }
}

impl std::error::Error for SwapError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{COLS, ROWS};
    use crate::matching::has_runs;
    use crate::script::replay;

    #[test]
    fn counters_json() {
        assert_eq!(
            serde_json::to_string(&Counters::default()).unwrap(),
            r#"{"moves":0,"longestChain":0,"stonesCleared":0}"#
        );
    }

    #[test]
    fn phase_json() {
        assert_eq!(serde_json::to_string(&Phase::GameOver).unwrap(), r#""gameOver""#);
    }

    #[test]
    fn swap_error_display() {
        assert!(!SwapError::NotAdjacent.to_string().is_empty());
    }

    fn illegal_pair(state: &GameState) -> (Cell, Cell) {
        for col in 0..COLS as u8 {
            for row in 0..ROWS as u8 {
                let a = Cell::new(col, row);
                for b in [Cell::new(col + 1, row), Cell::new(col, row + 1)] {
                    if b.in_bounds() && !is_legal_swap(state.board(), a, b) {
                        return (a, b);
                    }
                }
            }
        }
        panic!("no illegal pair");
    }

    #[test]
    fn new_is_valid() {
        for seed in [0u64, 1, 2, 42, 999, u64::MAX] {
            let s = GameState::new(seed);
            assert_eq!(s.phase(), Phase::Playing);
            assert!(s.board().is_full());
            assert!(!has_runs(s.board()));
            assert!(s.find_legal_move().is_some());
            assert_eq!(s.counters(), Counters::default());
            assert_eq!(s.seed(), seed);
        }
    }

    #[test]
    fn new_deterministic() {
        assert_eq!(GameState::new(7), GameState::new(7));
        assert_ne!(GameState::new(1).board(), GameState::new(2).board());
    }

    #[test]
    fn swap_not_playing() {
        let mut s = GameState::new(3);
        s.phase = Phase::GameOver;
        let before = s.clone();
        assert_eq!(s.swap(Cell::new(0, 0), Cell::new(1, 0)).unwrap_err(), SwapError::NotPlaying);
        assert_eq!(s, before);
    }

    #[test]
    fn swap_out_of_bounds() {
        let mut s = GameState::new(3);
        let before = s.clone();
        assert_eq!(s.swap(Cell::new(8, 0), Cell::new(7, 0)).unwrap_err(), SwapError::OutOfBounds);
        assert_eq!(s, before);
    }

    #[test]
    fn swap_not_adjacent() {
        let mut s = GameState::new(3);
        let before = s.clone();
        let c = Cell::new(2, 2);
        for other in [c, Cell::new(3, 3), Cell::new(4, 2)] {
            assert_eq!(s.swap(c, other).unwrap_err(), SwapError::NotAdjacent);
            assert_eq!(s, before);
        }
    }

    #[test]
    fn swap_illegal_reverts() {
        let mut s = GameState::new(5);
        let (a, b) = illegal_pair(&s);
        let before = s.clone();
        let script = s.swap(a, b).unwrap();
        assert_eq!(script.lead, vec![Step::Swap { a, b }, Step::Revert { a, b }]);
        assert!(script.waves.is_empty());
        assert!(script.tail.is_empty());
        assert_eq!(s, before);
    }

    #[test]
    fn swap_legal_updates_state() {
        let mut s = GameState::new(11);
        let (a, b) = s.find_legal_move().unwrap();
        let script = s.swap(a, b).unwrap();
        assert_eq!(script.lead, vec![Step::Swap { a, b }]);
        assert!(!script.waves.is_empty());
        for (i, w) in script.waves.iter().enumerate() {
            assert_eq!(w.chain as usize, i + 1);
        }
        assert!(s.board().is_full());
        assert!(!has_runs(s.board()));
        assert_eq!(s.counters().moves, 1);
        assert_eq!(s.counters().longest_chain as usize, script.waves.len());
        let mut total = 0usize;
        for w in &script.waves {
            for st in &w.steps {
                if let Step::Clear { cells } = st {
                    total += cells.len();
                }
            }
        }
        assert_eq!(s.counters().stones_cleared as usize, total);
        assert_eq!(script.snapshot, s.snapshot());
    }

    #[test]
    fn replay_matches_over_moves() {
        let mut s = GameState::new(21);
        for _ in 0..30 {
            if s.phase() != Phase::Playing {
                break;
            }
            let before = *s.board();
            let (a, b) = s.find_legal_move().unwrap();
            let script = s.swap(a, b).unwrap();
            assert_eq!(replay(&before, &script), Ok(script.snapshot.board));
        }
    }

    #[test]
    fn serde_round_trip_continues_identically() {
        let mut s = GameState::new(8);
        let (a, b) = s.find_legal_move().unwrap();
        s.swap(a, b).unwrap();
        let json = serde_json::to_string(&s).unwrap();
        let mut t: GameState = serde_json::from_str(&json).unwrap();
        assert_eq!(s, t);
        if let Some((a, b)) = s.find_legal_move() {
            assert_eq!(s.swap(a, b).unwrap(), t.swap(a, b).unwrap());
            assert_eq!(s, t);
        }
    }

    #[test]
    fn play_is_deterministic() {
        let mut x = GameState::new(42);
        let mut y = GameState::new(42);
        for _ in 0..30 {
            let Some((a, b)) = x.find_legal_move() else { break };
            assert_eq!(x.swap(a, b).unwrap(), y.swap(a, b).unwrap());
        }
        assert_eq!(x, y);
    }
}
