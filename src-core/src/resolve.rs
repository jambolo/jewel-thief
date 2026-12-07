//! Resolution hooks for observing cascades.

use crate::board::{Board, COLS, Cell, ROWS, Stone};
use crate::matching::{MatchGroup, match_groups};
use crate::rng::GameRng;
use crate::script::{FallMove, Step, Wave};

pub trait ResolveHooks {
    fn on_group(&mut self, _chain: u32, _group: &MatchGroup) {}
}

#[derive(Clone, Copy, Debug, Default)]
pub struct NoHooks;

impl ResolveHooks for NoHooks {}

fn apply_gravity(board: &mut Board) -> Vec<FallMove> {
    let mut moves = Vec::new();
    for col in 0..COLS as u8 {
        let mut dest: u8 = ROWS as u8 - 1;
        for row in (0..ROWS as u8).rev() {
            let from = Cell::new(col, row);
            if let Some(stone) = board.get(from) {
                if row != dest {
                    let to = Cell::new(col, dest);
                    board.set(to, Some(stone));
                    board.set(from, None);
                    moves.push(FallMove { from, to });
                }
                dest = dest.saturating_sub(1);
            }
        }
    }
    moves
}

fn spawn_stones(board: &mut Board, rng: &mut GameRng) -> (Vec<Cell>, Vec<crate::board::Color>) {
    let mut cells = Vec::new();
    let mut colors = Vec::new();
    for col in 0..COLS as u8 {
        for row in 0..ROWS as u8 {
            let cell = Cell::new(col, row);
            if board.get(cell).is_none() {
                let color = rng.next_color();
                board.set(cell, Some(Stone::plain(color)));
                cells.push(cell);
                colors.push(color);
            }
        }
    }
    (cells, colors)
}

/// Resolves all matches on the board through clear/fall/spawn waves until stable.
pub fn resolve(board: &mut Board, rng: &mut GameRng, hooks: &mut impl ResolveHooks) -> Vec<Wave> {
    let mut waves = Vec::new();
    let mut chain: u32 = 1;
    loop {
        let groups = match_groups(board);
        if groups.is_empty() {
            break;
        }
        let mut steps = Vec::new();
        for group in &groups {
            hooks.on_group(chain, group);
            steps.push(Step::Clear {
                cells: group.cells.clone(),
            });
        }
        for group in &groups {
            for &cell in &group.cells {
                board.set(cell, None);
            }
        }
        let moves = apply_gravity(board);
        steps.push(Step::Fall { moves });
        let (cells, colors) = spawn_stones(board, rng);
        steps.push(Step::Spawn { cells, colors });
        waves.push(Wave { chain, steps });
        chain += 1;
    }
    waves
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Color;
    use crate::matching::has_runs;

    fn base() -> [[Color; 8]; 8] {
        let mut c = [[Color::Ruby; 8]; 8];
        for (row, r) in c.iter_mut().enumerate() {
            for (col, v) in r.iter_mut().enumerate() {
                *v = Color::ALL[(col + row) % 3];
            }
        }
        c
    }

    fn board_with(cells: &[(usize, usize)]) -> Board {
        let mut c = base();
        for &(col, row) in cells {
            c[row][col] = Color::Diamond;
        }
        Board::from_colors(c)
    }

    struct Counter {
        calls: Vec<u32>,
    }
    impl ResolveHooks for Counter {
        fn on_group(&mut self, chain: u32, _group: &MatchGroup) {
            self.calls.push(chain);
        }
    }

    #[test]
    fn no_runs_is_noop() {
        let mut board = board_with(&[]);
        let orig = board;
        let mut rng = GameRng::from_seed(1);
        let rng0 = rng.clone();
        let waves = resolve(&mut board, &mut rng, &mut NoHooks);
        assert!(waves.is_empty());
        assert_eq!(board, orig);
        assert_eq!(rng, rng0);
    }

    #[test]
    fn first_wave_is_predictable() {
        let mut board = board_with(&[(0, 7), (1, 7), (2, 7)]);
        let mut rng = GameRng::from_seed(7);
        let mut probe = rng.clone();
        let waves = resolve(&mut board, &mut rng, &mut NoHooks);
        let mut moves = Vec::new();
        for c in 0..3u8 {
            for r in (0..7u8).rev() {
                moves.push(FallMove {
                    from: Cell::new(c, r),
                    to: Cell::new(c, r + 1),
                });
            }
        }
        let colors: Vec<Color> = (0..3).map(|_| probe.next_color()).collect();
        let expected = vec![
            Step::Clear {
                cells: vec![Cell::new(0, 7), Cell::new(1, 7), Cell::new(2, 7)],
            },
            Step::Fall { moves },
            Step::Spawn {
                cells: vec![Cell::new(0, 0), Cell::new(1, 0), Cell::new(2, 0)],
                colors,
            },
        ];
        assert_eq!(waves[0].chain, 1);
        assert_eq!(waves[0].steps, expected);
    }

    #[test]
    fn final_invariants_hold() {
        for seed in 0..20u64 {
            let mut board = board_with(&[(0, 7), (1, 7), (2, 7), (4, 3), (4, 4), (4, 5)]);
            let mut rng = GameRng::from_seed(seed);
            let waves = resolve(&mut board, &mut rng, &mut NoHooks);
            assert!(board.is_full());
            assert!(!has_runs(&board));
            for (i, w) in waves.iter().enumerate() {
                assert_eq!(w.chain, i as u32 + 1);
                let n = w.steps.len();
                assert!(matches!(w.steps[n - 2], Step::Fall { .. }));
                let cleared: usize = w
                    .steps
                    .iter()
                    .map(|s| if let Step::Clear { cells } = s { cells.len() } else { 0 })
                    .sum();
                match &w.steps[n - 1] {
                    Step::Spawn { cells, colors } => {
                        assert_eq!(cells.len(), cleared);
                        assert_eq!(colors.len(), cleared);
                    }
                    _ => panic!("last step must be spawn"),
                }
            }
        }
    }

    #[test]
    fn l_shape_is_one_clear() {
        let mut board = board_with(&[(1, 5), (1, 6), (1, 7), (2, 7), (3, 7)]);
        let mut rng = GameRng::from_seed(3);
        let waves = resolve(&mut board, &mut rng, &mut NoHooks);
        let clears: Vec<&Step> = waves[0].steps.iter().filter(|s| matches!(s, Step::Clear { .. })).collect();
        assert_eq!(clears.len(), 1);
        match clears[0] {
            Step::Clear { cells } => assert_eq!(cells.len(), 5),
            _ => unreachable!(),
        }
    }

    #[test]
    fn two_runs_two_clears_in_order() {
        let mut board = board_with(&[(5, 0), (5, 1), (5, 2), (0, 6), (1, 6), (2, 6)]);
        let mut rng = GameRng::from_seed(3);
        let waves = resolve(&mut board, &mut rng, &mut NoHooks);
        let firsts: Vec<Cell> = waves[0]
            .steps
            .iter()
            .filter_map(|s| {
                if let Step::Clear { cells } = s {
                    cells.first().copied()
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(firsts, vec![Cell::new(5, 0), Cell::new(0, 6)]);
    }

    #[test]
    fn hooks_called_once_per_clear() {
        let mut board = board_with(&[(5, 0), (5, 1), (5, 2), (0, 6), (1, 6), (2, 6)]);
        let mut rng = GameRng::from_seed(11);
        let mut counter = Counter { calls: Vec::new() };
        let waves = resolve(&mut board, &mut rng, &mut counter);
        let clears: usize = waves
            .iter()
            .map(|w| w.steps.iter().filter(|s| matches!(s, Step::Clear { .. })).count())
            .sum();
        assert_eq!(counter.calls.len(), clears);
        assert_eq!(counter.calls.first(), Some(&1));
    }

    #[test]
    fn deterministic() {
        let run = || {
            let mut board = board_with(&[(0, 7), (1, 7), (2, 7)]);
            let mut rng = GameRng::from_seed(42);
            let waves = resolve(&mut board, &mut rng, &mut NoHooks);
            (waves, board)
        };
        assert_eq!(run(), run());
    }
}
