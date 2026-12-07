//! Legal-move discovery.

use crate::board::{Board, Cell, Color};

/// Length of the same-color streak through `cell` along the step `(dc, dr)` in both directions (including `cell`).
fn line_len(board: &Board, cell: Cell, color: Color, dc: i16, dr: i16) -> usize {
    let mut total = 1;
    for sign in [1i16, -1] {
        let mut c = i16::from(cell.col);
        let mut r = i16::from(cell.row);
        loop {
            c += dc * sign;
            r += dr * sign;
            let (Ok(cc), Ok(rr)) = (u8::try_from(c), u8::try_from(r)) else {
                break;
            };
            match board.get(Cell::new(cc, rr)) {
                Some(s) if s.color() == Some(color) => total += 1,
                _ => break,
            }
        }
    }
    total
}

/// True when the stone at `cell` is part of a run of at least three same-color stones.
fn run_through(board: &Board, cell: Cell) -> bool {
    let Some(color) = board.get(cell).and_then(|s| s.color()) else {
        return false;
    };
    line_len(board, cell, color, 1, 0) >= 3 || line_len(board, cell, color, 0, 1) >= 3
}

/// A swap is legal when both cells are in bounds, adjacent, occupied, and the swap creates a run.
pub fn is_legal_swap(board: &Board, a: Cell, b: Cell) -> bool {
    if !a.in_bounds() || !b.in_bounds() || !a.is_adjacent(&b) {
        return false;
    }
    if board.get(a).is_none() || board.get(b).is_none() {
        return false;
    }
    if board.get(a).is_some_and(|s| s.is_master_key()) || board.get(b).is_some_and(|s| s.is_master_key()) {
        return true;
    }
    let mut copy = *board;
    copy.swap(a, b);
    run_through(&copy, a) || run_through(&copy, b)
}

fn candidates(col: u8, row: u8) -> [(Cell, Cell); 2] {
    let cell = Cell::new(col, row);
    [(cell, Cell::new(col + 1, row)), (cell, Cell::new(col, row + 1))]
}

/// All legal swaps in row-major scan order, right neighbour before down neighbour.
pub fn legal_moves(board: &Board) -> Vec<(Cell, Cell)> {
    let mut out = Vec::new();
    for row in 0..8u8 {
        for col in 0..8u8 {
            for (a, b) in candidates(col, row) {
                if is_legal_swap(board, a, b) {
                    out.push((a, b));
                }
            }
        }
    }
    out
}

/// The first legal swap in the same order as [`legal_moves`], without building the list.
pub fn find_legal_move(board: &Board) -> Option<(Cell, Cell)> {
    for row in 0..8u8 {
        for col in 0..8u8 {
            for (a, b) in candidates(col, row) {
                if is_legal_swap(board, a, b) {
                    return Some((a, b));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{COLS, ROWS, Stone};

    fn base() -> Board {
        let mut colors = [[Color::Ruby; COLS]; ROWS];
        for (row, line) in colors.iter_mut().enumerate() {
            for (col, c) in line.iter_mut().enumerate() {
                *c = Color::ALL[(col + row) % 3];
            }
        }
        Board::from_colors(colors)
    }

    fn with_diamonds(cells: &[(u8, u8)]) -> Board {
        let mut b = base();
        for &(c, r) in cells {
            b.set(Cell::new(c, r), Some(Stone::plain(Color::Diamond)));
        }
        b
    }

    fn c(col: u8, row: u8) -> Cell {
        Cell::new(col, row)
    }

    #[test]
    fn base_board_has_no_moves() {
        let b = base();
        assert_eq!(find_legal_move(&b), None);
        assert!(legal_moves(&b).is_empty());
    }

    #[test]
    fn horizontal_swap_legal_both_orders() {
        let b = with_diamonds(&[(0, 0), (1, 0), (3, 0)]);
        assert!(is_legal_swap(&b, c(2, 0), c(3, 0)));
        assert!(is_legal_swap(&b, c(3, 0), c(2, 0)));
    }

    #[test]
    fn vertical_swap_legal_both_orders() {
        let b = with_diamonds(&[(0, 0), (0, 1), (1, 2)]);
        assert!(is_legal_swap(&b, c(0, 2), c(1, 2)));
        assert!(is_legal_swap(&b, c(1, 2), c(0, 2)));
        let b = with_diamonds(&[(0, 0), (0, 1), (0, 3)]);
        assert!(is_legal_swap(&b, c(0, 2), c(0, 3)));
        assert!(is_legal_swap(&b, c(0, 3), c(0, 2)));
    }

    #[test]
    fn same_color_swap_illegal() {
        let b = with_diamonds(&[(0, 0), (1, 0)]);
        assert!(!is_legal_swap(&b, c(0, 0), c(1, 0)));
    }

    #[test]
    fn non_adjacent_diagonal_identical_illegal() {
        let b = with_diamonds(&[(0, 0), (1, 0), (3, 0)]);
        assert!(!is_legal_swap(&b, c(1, 0), c(3, 0)));
        assert!(!is_legal_swap(&b, c(2, 0), c(3, 1)));
        assert!(!is_legal_swap(&b, c(2, 0), c(2, 0)));
    }

    #[test]
    fn out_of_bounds_is_false() {
        let b = with_diamonds(&[(7, 7)]);
        assert!(!is_legal_swap(&b, c(7, 7), c(8, 7)));
        assert!(!is_legal_swap(&b, c(8, 7), c(7, 7)));
        assert!(!is_legal_swap(&b, c(0, 0), c(0, 255)));
        assert!(!is_legal_swap(&b, c(7, 7), c(7, 8)));
    }

    #[test]
    fn corner_move_detected() {
        let b = with_diamonds(&[(7, 5), (7, 6), (6, 7)]);
        assert!(is_legal_swap(&b, c(6, 7), c(7, 7)));
        assert!(legal_moves(&b).contains(&(c(6, 7), c(7, 7))));
    }

    #[test]
    fn find_matches_first_of_list() {
        let b = with_diamonds(&[(0, 0), (1, 0), (3, 0), (7, 5), (7, 6), (6, 7)]);
        let all = legal_moves(&b);
        assert!(all.len() >= 2);
        assert_eq!(find_legal_move(&b), all.first().copied());
    }

    #[test]
    fn empty_cell_swap_illegal() {
        let mut b = with_diamonds(&[(0, 0), (1, 0), (3, 0)]);
        b.set(c(2, 0), None);
        assert!(!is_legal_swap(&b, c(2, 0), c(3, 0)));
        assert!(!is_legal_swap(&b, c(3, 0), c(2, 0)));
    }

    fn with_key(col: u8, row: u8) -> Board {
        let mut b = base();
        b.set(c(col, row), Some(Stone::MasterKey));
        b
    }

    #[test]
    fn rule_r05_key_breaks_runs() {
        let mut b = with_diamonds(&[(0, 0), (1, 0), (3, 0), (4, 0)]);
        b.set(c(2, 0), Some(Stone::MasterKey));
        assert!(!crate::matching::has_runs(&b));
        assert!(crate::matching::find_runs(&b).is_empty());
    }

    #[test]
    fn rule_r05_key_swaps_always_legal() {
        let b = with_key(3, 3);
        for n in [c(3, 2), c(3, 4), c(2, 3), c(4, 3)] {
            assert!(is_legal_swap(&b, c(3, 3), n));
            assert!(is_legal_swap(&b, n, c(3, 3)));
        }
    }

    #[test]
    fn rule_r05_key_on_board_gives_legal_move() {
        let b = with_key(3, 3);
        assert_eq!(find_legal_move(&b), Some((c(3, 2), c(3, 3))));
    }
}
