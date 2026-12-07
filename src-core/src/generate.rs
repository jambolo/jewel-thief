//! Board generation.

use crate::board::{Board, Cell, Color, Stone};
use crate::moves::find_legal_move;
use crate::rng::GameRng;

fn color_at(board: &Board, col: u8, row: u8) -> Option<Color> {
    board.get(Cell::new(col, row)).and_then(|s| s.color())
}

fn would_run(board: &Board, col: u8, row: u8, c: Color) -> bool {
    let horizontal = col >= 2 && color_at(board, col - 1, row) == Some(c) && color_at(board, col - 2, row) == Some(c);
    let vertical = row >= 2 && color_at(board, col, row - 1) == Some(c) && color_at(board, col, row - 2) == Some(c);
    horizontal || vertical
}

/// Generate a full board with no runs and at least one legal move.
pub fn generate_board(rng: &mut GameRng) -> Board {
    loop {
        let mut board = Board::empty();
        for row in 0..8u8 {
            for col in 0..8u8 {
                loop {
                    let c = rng.next_color();
                    if would_run(&board, col, row, c) {
                        continue;
                    }
                    board.set(Cell::new(col, row), Some(Stone::plain(c)));
                    break;
                }
            }
        }
        if find_legal_move(&board).is_some() {
            return board;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matching::has_runs;

    #[test]
    fn boards_are_valid() {
        for seed in 0..50u64 {
            let board = generate_board(&mut GameRng::from_seed(seed));
            assert!(board.is_full());
            assert!(!has_runs(&board));
            assert!(find_legal_move(&board).is_some());
        }
    }

    #[test]
    fn same_seed_is_deterministic() {
        let mut a = GameRng::from_seed(7);
        let mut b = GameRng::from_seed(7);
        assert_eq!(generate_board(&mut a), generate_board(&mut b));
        assert_eq!(a, b);
    }

    #[test]
    fn different_seeds_differ() {
        let a = generate_board(&mut GameRng::from_seed(1));
        let b = generate_board(&mut GameRng::from_seed(2));
        assert_ne!(a, b);
    }

    #[test]
    fn consecutive_boards_differ() {
        let mut rng = GameRng::from_seed(3);
        let a = generate_board(&mut rng);
        let b = generate_board(&mut rng);
        assert_ne!(a, b);
    }
}
