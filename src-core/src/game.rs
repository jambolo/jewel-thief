//! Game state and snapshot types.

use crate::board::{Board, Cell};
use crate::generate::generate_board;
use crate::moves::{find_legal_move, is_legal_swap};
use crate::resolve::{Totals, resolve_swap};
use crate::rng::GameRng;
use crate::script::{MoveScript, Step};
use crate::tuning::Tuning;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Playing,
    JobComplete,
    GameOver,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub moves: u32,
    pub take: u64,
    pub jobs_completed: u32,
    pub stones_taken: u64,
    pub longest_chain: u32,
    pub charged_made: u32,
    pub keys_made: u32,
    pub time_played_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub board: Board,
    pub phase: Phase,
    pub seed: u64,
    pub job: u32,
    pub take: u64,
    pub haul: u64,
    pub haul_target: u64,
    pub stats: Stats,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameState {
    board: Board,
    rng: GameRng,
    seed: u64,
    phase: Phase,
    job: u32,
    haul: u64,
    stats: Stats,
}

/// Cost of a paid tip-off on the given job.
pub fn tip_cost(tuning: &Tuning, job: u32) -> u64 {
    tuning.tip.saturating_mul(tuning.multiplier_x2(job)) / 2
}

fn phase_after_move(haul: u64, target: u64, has_legal_move: impl FnOnce() -> bool) -> Phase {
    if haul >= target {
        Phase::JobComplete
    } else if has_legal_move() {
        Phase::Playing
    } else {
        Phase::GameOver
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionError {
    NotPlaying,
    NotJobComplete,
    NoLegalMove,
}

impl std::fmt::Display for ActionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ActionError::NotPlaying => write!(f, "game is not in play"),
            ActionError::NotJobComplete => write!(f, "job is not complete"),
            ActionError::NoLegalMove => write!(f, "no legal move available"),
        }
    }
}

impl std::error::Error for ActionError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TipOff {
    pub a: Cell,
    pub b: Cell,
    pub cost: u64,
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
            job: 1,
            haul: 0,
            stats: Stats::default(),
        }
    }

    /// Test constructor: a playing state on the given board without generation.
    #[doc(hidden)]
    pub fn with_board(seed: u64, board: Board, job: u32) -> GameState {
        GameState {
            board,
            rng: GameRng::from_seed(seed),
            seed,
            phase: Phase::Playing,
            job,
            haul: 0,
            stats: Stats::default(),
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
        let mut totals = Totals {
            job: self.job,
            take: self.stats.take,
            haul: self.haul,
        };
        let waves = resolve_swap(&mut self.board, &mut self.rng, &Tuning::default(), &mut totals, a, b);
        self.stats.take = totals.take;
        self.haul = totals.haul;
        let mut cleared: u64 = 0;
        let mut charged: u32 = 0;
        let mut keys: u32 = 0;
        for wave in &waves {
            for step in &wave.steps {
                match step {
                    Step::Clear { cells, .. } => {
                        cleared = cleared.saturating_add(u64::try_from(cells.len()).unwrap_or(u64::MAX));
                    }
                    Step::Create { special, .. } => {
                        if special.is_charged() {
                            charged = charged.saturating_add(1);
                        }
                        if special.is_master_key() {
                            keys = keys.saturating_add(1);
                        }
                    }
                    _ => {}
                }
            }
        }
        let chain = u32::try_from(waves.len()).unwrap_or(u32::MAX);
        self.stats.moves = self.stats.moves.saturating_add(1);
        self.stats.longest_chain = self.stats.longest_chain.max(chain);
        self.stats.stones_taken = self.stats.stones_taken.saturating_add(cleared);
        self.stats.charged_made = self.stats.charged_made.saturating_add(charged);
        self.stats.keys_made = self.stats.keys_made.saturating_add(keys);
        let board = &self.board;
        self.phase = phase_after_move(self.haul, self.haul_target(), || find_legal_move(board).is_some());
        let mut tail = Vec::new();
        match self.phase {
            Phase::JobComplete => {
                self.stats.jobs_completed = self.stats.jobs_completed.saturating_add(1);
                tail.push(Step::JobComplete);
            }
            Phase::GameOver => tail.push(Step::GameOver),
            Phase::Playing => {}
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

    /// Free hint: a legal move, with no state change.
    pub fn hint(&self) -> Option<(Cell, Cell)> {
        self.find_legal_move()
    }

    /// Paid tip-off: reveals a legal move and charges the nominal cost (floored at zero).
    pub fn tip_off(&mut self) -> Result<TipOff, ActionError> {
        if self.phase != Phase::Playing {
            return Err(ActionError::NotPlaying);
        }
        let (a, b) = find_legal_move(&self.board).ok_or(ActionError::NoLegalMove)?;
        let cost = tip_cost(&Tuning::default(), self.job);
        self.stats.take = self.stats.take.saturating_sub(cost);
        self.haul = self.haul.saturating_sub(cost);
        Ok(TipOff { a, b, cost })
    }

    /// Advance from a completed job to the next one.
    pub fn next_job(&mut self) -> Result<Snapshot, ActionError> {
        if self.phase != Phase::JobComplete {
            return Err(ActionError::NotJobComplete);
        }
        self.job = self.job.saturating_add(1);
        self.haul = 0;
        self.board = generate_board(&mut self.rng);
        self.phase = Phase::Playing;
        Ok(self.snapshot())
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            board: self.board,
            phase: self.phase,
            seed: self.seed,
            job: self.job,
            take: self.stats.take,
            haul: self.haul,
            haul_target: self.haul_target(),
            stats: self.stats,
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

    pub fn stats(&self) -> Stats {
        self.stats
    }

    pub fn set_time_played_ms(&mut self, ms: u64) {
        self.stats.time_played_ms = ms;
    }

    pub fn job(&self) -> u32 {
        self.job
    }

    pub fn take(&self) -> u64 {
        self.stats.take
    }

    pub fn haul(&self) -> u64 {
        self.haul
    }

    pub fn haul_target(&self) -> u64 {
        Tuning::default().haul_target(self.job)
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
mod rule_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{COLS, ROWS};
    use crate::matching::has_runs;
    use crate::script::replay;

    #[test]
    fn stats_json() {
        assert_eq!(
            serde_json::to_string(&Stats::default()).unwrap(),
            r#"{"moves":0,"take":0,"jobsCompleted":0,"stonesTaken":0,"longestChain":0,"chargedMade":0,"keysMade":0,"timePlayedMs":0}"#
        );
    }

    #[test]
    fn phase_json() {
        assert_eq!(serde_json::to_string(&Phase::GameOver).unwrap(), r#""gameOver""#);
        assert_eq!(serde_json::to_string(&Phase::JobComplete).unwrap(), r#""jobComplete""#);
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
            assert_eq!(s.stats(), Stats::default());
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
        assert_eq!(s.stats().moves, 1);
        assert_eq!(s.stats().longest_chain as usize, script.waves.len());
        let mut total = 0usize;
        for w in &script.waves {
            for st in &w.steps {
                if let Step::Clear { cells, .. } = st {
                    total += cells.len();
                }
            }
        }
        assert_eq!(s.stats().stones_taken as usize, total);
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
            if x.phase() != Phase::Playing {
                break;
            }
            let Some((a, b)) = x.find_legal_move() else { break };
            assert_eq!(x.swap(a, b).unwrap(), y.swap(a, b).unwrap());
        }
        assert_eq!(x, y);
    }

    fn base_board() -> Board {
        let mut c = [[crate::board::Color::Ruby; COLS]; ROWS];
        for (row, r) in c.iter_mut().enumerate() {
            for (col, v) in r.iter_mut().enumerate() {
                *v = crate::board::Color::ALL[(col + row) % 3];
            }
        }
        Board::from_colors(c)
    }

    #[test]
    fn with_board_initial_values() {
        let s = GameState::with_board(4, base_board(), 3);
        assert_eq!((s.job(), s.take(), s.haul()), (3, 0, 0));
        assert_eq!(s.phase(), Phase::Playing);
        assert_eq!(s.stats(), Stats::default());
        let n = GameState::new(4);
        assert_eq!((n.job(), n.take(), n.haul()), (1, 0, 0));
    }

    #[test]
    fn swap_updates_take_and_haul() {
        let mut s = GameState::new(11);
        let (a, b) = s.find_legal_move().unwrap();
        let script = s.swap(a, b).unwrap();
        let mut sum = 0u64;
        let mut last = 0u64;
        for w in &script.waves {
            if let Some(Step::Score { gain, take, .. }) = w.steps.last() {
                sum += gain;
                last = *take;
            }
        }
        assert_eq!(s.take(), last);
        assert_eq!(s.haul(), last);
        assert_eq!(s.take(), sum);
    }

    #[test]
    fn key_swap_replays() {
        let mut board = base_board();
        board.set(Cell::new(3, 3), Some(crate::board::Stone::MasterKey));
        let mut s = GameState::with_board(9, board, 1);
        let before = *s.board();
        let script = s.swap(Cell::new(3, 2), Cell::new(3, 3)).unwrap();
        assert_eq!(
            script.lead,
            vec![Step::Swap {
                a: Cell::new(3, 2),
                b: Cell::new(3, 3)
            }]
        );
        assert_eq!(replay(&before, &script), Ok(script.snapshot.board));
    }
}
