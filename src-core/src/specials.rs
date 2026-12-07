//! Which special a match group creates and where it is placed.

use crate::board::{Cell, Stone};
use crate::matching::MatchGroup;

/// The special stone a group creates, if any (at most one per group).
pub fn special_for(group: &MatchGroup) -> Option<Stone> {
    if group.runs.iter().any(|r| r.len() >= 5) {
        Some(Stone::MasterKey)
    } else if group.runs.iter().any(|r| r.len() == 4) || group.runs.len() >= 2 {
        Some(Stone::charged(group.color))
    } else {
        None
    }
}

/// The middle cell of a run (left of centre for even row runs, lower for even column runs).
pub fn run_middle(run: &[Cell]) -> Option<Cell> {
    let mut cells = run.to_vec();
    cells.sort();
    let len = cells.len();
    let first = cells.first()?;
    let is_row = cells.iter().all(|c| c.row == first.row);
    let idx = if is_row { (len - 1) / 2 } else { len / 2 };
    cells.get(idx).copied()
}

/// The smallest cell contained in at least two runs of the group.
pub fn intersection(group: &MatchGroup) -> Option<Cell> {
    group
        .runs
        .iter()
        .flatten()
        .filter(|c| group.runs.iter().filter(|r| r.contains(c)).count() >= 2)
        .min()
        .copied()
}

/// Where the group's special is placed; `swap` is the player's swap `(a, b)` when this is the player's wave.
pub fn placement(group: &MatchGroup, swap: Option<(Cell, Cell)>) -> Option<Cell> {
    if let Some((a, b)) = swap {
        if group.cells.contains(&b) {
            return Some(b);
        }
        if group.cells.contains(&a) {
            return Some(a);
        }
    }
    let cascade = if group.runs.len() >= 2 {
        intersection(group)
    } else {
        group.runs.first().and_then(|r| run_middle(r))
    };
    cascade.or_else(|| group.cells.first().copied())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Board, Color};
    use crate::matching::match_groups;

    fn groups(cells: &[(u8, u8)]) -> Vec<MatchGroup> {
        let mut colors = [[Color::Ruby; 8]; 8];
        for (row, line) in colors.iter_mut().enumerate() {
            for (col, slot) in line.iter_mut().enumerate() {
                *slot = Color::ALL[(col + row) % 3];
            }
        }
        let mut board = Board::from_colors(colors);
        for &(c, r) in cells {
            board.set(Cell::new(c, r), Some(Stone::plain(Color::Diamond)));
        }
        match_groups(&board)
    }

    fn one(cells: &[(u8, u8)]) -> MatchGroup {
        let mut g = groups(cells);
        assert_eq!(g.len(), 1);
        g.remove(0)
    }

    fn c(col: u8, row: u8) -> Cell {
        Cell::new(col, row)
    }

    #[test]
    fn special_for_cases() {
        assert_eq!(special_for(&one(&[(2, 4), (3, 4), (4, 4)])), None);
        let four = [(2, 4), (3, 4), (4, 4), (5, 4)];
        assert_eq!(special_for(&one(&four)), Some(Stone::charged(Color::Diamond)));
        let l = [(0, 5), (0, 6), (0, 7), (1, 7), (2, 7)];
        assert_eq!(special_for(&one(&l)), Some(Stone::charged(Color::Diamond)));
        let col5 = [(5, 1), (5, 2), (5, 3), (5, 4), (5, 5)];
        assert_eq!(special_for(&one(&col5)), Some(Stone::MasterKey));
        let cross = [(1, 4), (2, 4), (3, 4), (4, 4), (5, 4), (3, 5), (3, 6)];
        assert_eq!(special_for(&one(&cross)), Some(Stone::MasterKey));
    }

    #[test]
    fn rule_r08_player_wave_prefers_b_then_a() {
        let g = one(&[(2, 4), (3, 4), (4, 4)]);
        assert_eq!(placement(&g, Some((c(2, 3), c(3, 4)))), Some(c(3, 4)));
        assert_eq!(placement(&g, Some((c(3, 4), c(3, 5)))), Some(c(3, 4)));
        assert_eq!(placement(&g, Some((c(0, 0), c(1, 0)))), Some(c(3, 4)));
    }

    #[test]
    fn rule_r09_cascade_intersection() {
        let l = one(&[(0, 5), (0, 6), (0, 7), (1, 7), (2, 7)]);
        assert_eq!(placement(&l, None), Some(c(0, 7)));
        let t = one(&[(2, 2), (3, 2), (4, 2), (3, 3), (3, 4)]);
        assert_eq!(placement(&t, None), Some(c(3, 2)));
        let two = one(&[(0, 2), (1, 2), (2, 2), (3, 2), (1, 3), (1, 4), (3, 3), (3, 4)]);
        assert_eq!(intersection(&two), Some(c(1, 2)));
        assert_eq!(placement(&two, None), Some(c(1, 2)));
    }

    #[test]
    fn rule_r09_cascade_middle() {
        assert_eq!(placement(&one(&[(2, 4), (3, 4), (4, 4)]), None), Some(c(3, 4)));
        assert_eq!(placement(&one(&[(2, 4), (3, 4), (4, 4), (5, 4)]), None), Some(c(3, 4)));
        assert_eq!(placement(&one(&[(5, 1), (5, 2), (5, 3), (5, 4)]), None), Some(c(5, 3)));
        assert_eq!(
            placement(&one(&[(5, 1), (5, 2), (5, 3), (5, 4), (5, 5)]), None),
            Some(c(5, 3))
        );
        assert_eq!(run_middle(&[]), None);
    }
}
