//! Integration tests for special-stone rules R01, R02, R03, R04, R10.

use jewel_thief_core::resolve::match_wave;
use jewel_thief_core::{Board, Cell, ClearCause, Color, GameRng, NoHooks, Step, Stone, Totals, Tuning};

fn base() -> Board {
    let mut grid = [[Color::ALL[0]; 8]; 8];
    for (row, line) in grid.iter_mut().enumerate() {
        for (col, c) in line.iter_mut().enumerate() {
            *c = Color::ALL[(col + row) % 3];
        }
    }
    Board::from_colors(grid)
}

fn c(col: u8, row: u8) -> Cell {
    Cell::new(col, row)
}

fn paint(board: &mut Board, cells: &[(u8, u8)], color: Color) {
    for &(col, row) in cells {
        board.set(c(col, row), Some(Stone::plain(color)));
    }
}

fn wave(board: &mut Board, chain: u32) -> Vec<Step> {
    let mut rng = GameRng::from_seed(7);
    let tuning = Tuning::default();
    let mut totals = Totals {
        job: 1,
        take: 0,
        haul: 0,
    };
    match_wave(board, &mut rng, &tuning, &mut totals, chain, None, &mut NoHooks)
        .expect("a wave")
        .steps
}

fn creates(steps: &[Step]) -> Vec<(Cell, Stone)> {
    steps
        .iter()
        .filter_map(|s| match s {
            Step::Create { cell, special } => Some((*cell, *special)),
            _ => None,
        })
        .collect()
}

fn diamond_wave(cells: &[(u8, u8)]) -> Vec<(Cell, Stone)> {
    let mut b = base();
    paint(&mut b, cells, Color::Diamond);
    creates(&wave(&mut b, 2))
}

#[test]
fn rule_r01_run_of_four_creates_charged_at_middle() {
    let got = diamond_wave(&[(0, 7), (1, 7), (2, 7), (3, 7)]);
    assert_eq!(got, vec![(c(1, 7), Stone::charged(Color::Diamond))]);
}

#[test]
fn rule_r01_run_of_three_creates_nothing() {
    assert!(diamond_wave(&[(0, 7), (1, 7), (2, 7)]).is_empty());
}

#[test]
fn rule_r02_l_shape_creates_charged_at_corner() {
    let got = diamond_wave(&[(0, 5), (0, 6), (0, 7), (1, 7), (2, 7)]);
    assert_eq!(got, vec![(c(0, 7), Stone::charged(Color::Diamond))]);
}

#[test]
fn rule_r02_t_shape_creates_charged_at_intersection() {
    let got = diamond_wave(&[(2, 2), (3, 2), (4, 2), (3, 3), (3, 4)]);
    assert_eq!(got, vec![(c(3, 2), Stone::charged(Color::Diamond))]);
}

#[test]
fn rule_r03_blast_chain_clipped_with_key() {
    let mut b = base();
    paint(&mut b, &[(0, 5), (0, 6)], Color::Diamond);
    b.set(c(0, 7), Some(Stone::charged(Color::Diamond)));
    b.set(c(1, 6), Some(Stone::charged(Color::Topaz)));
    b.set(c(2, 6), Some(Stone::MasterKey));
    let steps = wave(&mut b, 1);
    assert_eq!(steps.len(), 8);
    assert_eq!(
        steps[..5],
        [
            Step::Clear {
                cause: ClearCause::Match,
                cells: vec![c(0, 5), c(0, 6), c(0, 7)]
            },
            Step::Detonate { cell: c(0, 7) },
            Step::Clear {
                cause: ClearCause::Blast,
                cells: vec![c(1, 6), c(1, 7)]
            },
            Step::Detonate { cell: c(1, 6) },
            Step::Clear {
                cause: ClearCause::Blast,
                cells: vec![c(1, 5), c(2, 5), c(2, 6), c(2, 7)]
            },
        ]
    );
    assert!(matches!(steps[5], Step::Fall { .. }));
    assert!(matches!(steps[6], Step::Spawn { .. }));
    assert!(matches!(
        steps[7],
        Step::Score {
            raw: 150,
            gain: 150,
            take: 150,
            haul: 150,
            chain: 1
        }
    ));
}

#[test]
fn rule_r04_run_of_five_creates_master_key_at_middle() {
    let got = diamond_wave(&[(5, 1), (5, 2), (5, 3), (5, 4), (5, 5)]);
    assert_eq!(got, vec![(c(5, 3), Stone::MasterKey)]);
}

#[test]
fn rule_r04_five_run_crossing_beats_charged() {
    let got = diamond_wave(&[(1, 4), (2, 4), (3, 4), (4, 4), (5, 4), (3, 2), (3, 3)]);
    assert_eq!(got, vec![(c(3, 4), Stone::MasterKey)]);
}

#[test]
fn rule_r04_run_of_three_creates_nothing() {
    assert!(diamond_wave(&[(1, 4), (2, 4), (3, 4)]).is_empty());
}

#[test]
fn rule_r10_charged_in_match_detonates_then_recreates() {
    let mut b = base();
    paint(&mut b, &[(2, 4), (4, 4), (5, 4)], Color::Diamond);
    b.set(c(3, 4), Some(Stone::charged(Color::Diamond)));
    let steps = wave(&mut b, 2);
    assert_eq!(steps.len(), 7);
    assert_eq!(
        steps[..4],
        [
            Step::Clear {
                cause: ClearCause::Match,
                cells: vec![c(2, 4), c(3, 4), c(4, 4), c(5, 4)]
            },
            Step::Detonate { cell: c(3, 4) },
            Step::Clear {
                cause: ClearCause::Blast,
                cells: vec![c(2, 3), c(3, 3), c(4, 3), c(2, 5), c(3, 5), c(4, 5)]
            },
            Step::Create {
                cell: c(3, 4),
                special: Stone::charged(Color::Diamond)
            },
        ]
    );
    assert!(matches!(steps[4], Step::Fall { .. }));
    assert!(matches!(steps[5], Step::Spawn { .. }));
    assert!(matches!(steps[6], Step::Score { raw: 150, chain: 2, .. }));
    let mut charged = Vec::new();
    for row in 0..8u8 {
        for col in 0..8u8 {
            if let Some(s) = b.get(c(col, row))
                && s.is_charged()
            {
                charged.push(s.color());
            }
        }
    }
    assert_eq!(charged, vec![Some(Color::Diamond)]);
}
