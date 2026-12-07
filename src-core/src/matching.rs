//! Match detection types and run/group detection.

use crate::board::{Board, COLS, Cell, Color, ROWS};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchGroup {
    pub color: Color,
    pub cells: Vec<Cell>,
    pub runs: Vec<Vec<Cell>>,
}

fn color_at(board: &Board, col: usize, row: usize) -> Option<Color> {
    board.get(Cell::new(col as u8, row as u8)).and_then(|s| s.color())
}

/// Scans one line of `len` cells; `at(i)` gives the color at position `i`. Calls `emit(start, end)` (end exclusive)
/// for each maximal run of length >= 3.
fn scan_line(len: usize, at: &dyn Fn(usize) -> Option<Color>, emit: &mut dyn FnMut(usize, usize)) {
    let mut start = 0;
    while start < len {
        let Some(color) = at(start) else {
            start += 1;
            continue;
        };
        let mut end = start + 1;
        while end < len && at(end) == Some(color) {
            end += 1;
        }
        if end - start >= 3 {
            emit(start, end);
        }
        start = end;
    }
}

/// Every maximal run of >= 3 same-color cells: horizontal runs first, then vertical runs.
pub fn find_runs(board: &Board) -> Vec<Vec<Cell>> {
    let mut runs: Vec<Vec<Cell>> = Vec::new();
    for row in 0..ROWS {
        scan_line(COLS, &|c| color_at(board, c, row), &mut |s, e| {
            runs.push((s..e).map(|c| Cell::new(c as u8, row as u8)).collect());
        });
    }
    for col in 0..COLS {
        scan_line(ROWS, &|r| color_at(board, col, r), &mut |s, e| {
            runs.push((s..e).map(|r| Cell::new(col as u8, r as u8)).collect());
        });
    }
    runs
}

/// Runs merged into groups when they share a cell; groups ordered by their first cell.
pub fn match_groups(board: &Board) -> Vec<MatchGroup> {
    let mut groups: Vec<MatchGroup> = Vec::new();
    for run in find_runs(board) {
        let Some(color) = run.first().and_then(|c| board.get(*c)).and_then(|s| s.color()) else {
            continue;
        };
        let mut merged = run.clone();
        let mut merged_runs: Vec<Vec<Cell>> = Vec::new();
        let mut i = 0;
        while i < groups.len() {
            if groups[i].color == color && groups[i].cells.iter().any(|c| merged.contains(c)) {
                let g = groups.remove(i);
                merged.extend(g.cells);
                merged_runs.extend(g.runs);
                i = 0;
            } else {
                i += 1;
            }
        }
        merged.sort();
        merged.dedup();
        merged_runs.push(run);
        let all = find_runs(board);
        merged_runs.sort_by_key(|r| all.iter().position(|x| x == r));
        merged_runs.dedup();
        groups.push(MatchGroup {
            color,
            cells: merged,
            runs: merged_runs,
        });
    }
    groups.sort_by_key(|g| g.cells.first().copied());
    groups
}

/// True when the board contains at least one run.
pub fn has_runs(board: &Board) -> bool {
    let mut found = false;
    for row in 0..ROWS {
        scan_line(COLS, &|c| color_at(board, c, row), &mut |_, _| found = true);
        if found {
            return true;
        }
    }
    for col in 0..COLS {
        scan_line(ROWS, &|r| color_at(board, col, r), &mut |_, _| found = true);
        if found {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Stone;

    fn base() -> Board {
        let mut colors = [[Color::Ruby; COLS]; ROWS];
        for (r, row) in colors.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                *cell = Color::ALL[(c + r) % 3];
            }
        }
        Board::from_colors(colors)
    }

    fn paint(board: &mut Board, cells: &[(u8, u8)]) {
        for &(c, r) in cells {
            board.set(Cell::new(c, r), Some(Stone::plain(Color::Diamond)));
        }
    }

    fn cells(list: &[(u8, u8)]) -> Vec<Cell> {
        list.iter().map(|&(c, r)| Cell::new(c, r)).collect()
    }

    #[test]
    fn base_has_no_runs() {
        let b = base();
        assert!(find_runs(&b).is_empty());
        assert!(match_groups(&b).is_empty());
        assert!(!has_runs(&b));
    }

    #[test]
    fn horizontal_run_of_three() {
        let mut b = base();
        paint(&mut b, &[(2, 3), (3, 3), (4, 3)]);
        assert_eq!(find_runs(&b), vec![cells(&[(2, 3), (3, 3), (4, 3)])]);
        assert!(has_runs(&b));
    }

    #[test]
    fn vertical_run_of_three() {
        let mut b = base();
        paint(&mut b, &[(5, 1), (5, 2), (5, 3)]);
        assert_eq!(find_runs(&b), vec![cells(&[(5, 1), (5, 2), (5, 3)])]);
        assert!(has_runs(&b));
    }

    #[test]
    fn length_four_and_five_are_single_runs() {
        let mut b = base();
        paint(&mut b, &[(0, 0), (1, 0), (2, 0), (3, 0)]);
        assert_eq!(find_runs(&b).len(), 1);
        assert_eq!(find_runs(&b)[0].len(), 4);
        let mut b = base();
        paint(&mut b, &[(3, 2), (3, 3), (3, 4), (3, 5), (3, 6)]);
        assert_eq!(find_runs(&b).len(), 1);
        assert_eq!(find_runs(&b)[0].len(), 5);
    }

    #[test]
    fn l_shape_is_one_group() {
        let mut b = base();
        paint(&mut b, &[(0, 7), (1, 7), (2, 7), (0, 5), (0, 6)]);
        let g = match_groups(&b);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].color, Color::Diamond);
        assert_eq!(g[0].cells, cells(&[(0, 5), (0, 6), (0, 7), (1, 7), (2, 7)]));
    }

    #[test]
    fn t_shape_is_one_group() {
        let mut b = base();
        paint(&mut b, &[(2, 2), (3, 2), (4, 2), (3, 3), (3, 4)]);
        let g = match_groups(&b);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].cells.len(), 5);
    }

    #[test]
    fn separate_runs_are_ordered_groups() {
        let mut b = base();
        paint(&mut b, &[(5, 6), (6, 6), (7, 6), (0, 1), (1, 1), (2, 1)]);
        let g = match_groups(&b);
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].cells, cells(&[(0, 1), (1, 1), (2, 1)]));
        assert_eq!(g[1].cells, cells(&[(5, 6), (6, 6), (7, 6)]));
    }

    #[test]
    fn empty_cell_breaks_run() {
        let mut b = base();
        paint(&mut b, &[(1, 4), (2, 4), (3, 4)]);
        b.set(Cell::new(2, 4), None);
        assert!(find_runs(&b).is_empty());
        assert!(!has_runs(&b));
    }

    #[test]
    fn l_shape_runs_listed() {
        let mut b = base();
        paint(&mut b, &[(0, 7), (1, 7), (2, 7), (0, 5), (0, 6)]);
        let g = match_groups(&b);
        assert_eq!(
            g[0].runs,
            vec![cells(&[(0, 7), (1, 7), (2, 7)]), cells(&[(0, 5), (0, 6), (0, 7)])]
        );
    }

    #[test]
    fn master_key_breaks_run() {
        let mut b = base();
        paint(&mut b, &[(0, 4), (1, 4), (3, 4), (4, 4)]);
        b.set(Cell::new(2, 4), Some(Stone::MasterKey));
        assert!(find_runs(&b).is_empty());
    }

    #[test]
    fn charged_matches_like_plain() {
        let mut b = base();
        paint(&mut b, &[(1, 4), (2, 4), (3, 4)]);
        b.set(Cell::new(2, 4), Some(Stone::charged(Color::Diamond)));
        assert_eq!(find_runs(&b), vec![cells(&[(1, 4), (2, 4), (3, 4)])]);
    }
}
