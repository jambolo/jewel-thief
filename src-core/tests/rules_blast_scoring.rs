use jewel_thief_core::resolve::match_wave;
use jewel_thief_core::{Board, Cell, ClearCause, Color, GameRng, GameState, NoHooks, Step, Stone, Totals, Tuning};

fn base() -> Board {
    let mut rows = [[Color::Ruby; 8]; 8];
    for (row, r) in rows.iter_mut().enumerate() {
        for (col, c) in r.iter_mut().enumerate() {
            *c = Color::ALL[(col + row) % 3];
        }
    }
    Board::from_colors(rows)
}

fn c(col: u8, row: u8) -> Cell {
    Cell::new(col, row)
}

fn cells(list: &[(u8, u8)]) -> Vec<Cell> {
    list.iter().map(|&(col, row)| c(col, row)).collect()
}

fn blast_board() -> Board {
    let mut b = base();
    b.set(c(3, 4), Some(Stone::plain(Color::Diamond)));
    b.set(c(5, 4), Some(Stone::plain(Color::Diamond)));
    b.set(c(4, 4), Some(Stone::charged(Color::Diamond)));
    b
}

fn run_wave(board: &mut Board, tuning: &Tuning) -> Vec<Step> {
    let mut rng = GameRng::from_seed(1);
    let mut totals = Totals {
        job: 1,
        take: 0,
        haul: 0,
    };
    match_wave(board, &mut rng, tuning, &mut totals, 1, None, &mut NoHooks)
        .expect("a wave")
        .steps
}

fn score_raw(steps: &[Step]) -> u64 {
    match steps.last() {
        Some(Step::Score { raw, .. }) => *raw,
        other => panic!("last step not Score: {other:?}"),
    }
}

#[test]
fn example_e5_charged_blast_scores() {
    let mut b = blast_board();
    let steps = run_wave(&mut b, &Tuning::default());
    assert!(matches!(
        steps[0],
        Step::Clear {
            cause: ClearCause::Match,
            ..
        }
    ));
    assert_eq!(steps[1], Step::Detonate { cell: c(4, 4) });
    assert_eq!(
        steps[2],
        Step::Clear {
            cause: ClearCause::Blast,
            cells: cells(&[(3, 3), (4, 3), (5, 3), (3, 5), (4, 5), (5, 5)])
        }
    );
    assert_eq!(
        steps.last().unwrap(),
        &Step::Score {
            raw: 130,
            gain: 130,
            take: 130,
            haul: 130,
            chain: 1
        }
    );
}

#[test]
fn rule_r13_chained_detonation_same_wave() {
    let mut b = blast_board();
    b.set(c(5, 5), Some(Stone::charged(Color::Topaz)));
    let steps = run_wave(&mut b, &Tuning::default());
    assert_eq!(
        steps[0],
        Step::Clear {
            cause: ClearCause::Match,
            cells: cells(&[(3, 4), (4, 4), (5, 4)])
        }
    );
    assert_eq!(steps[1], Step::Detonate { cell: c(4, 4) });
    assert_eq!(
        steps[2],
        Step::Clear {
            cause: ClearCause::Blast,
            cells: cells(&[(3, 3), (4, 3), (5, 3), (3, 5), (4, 5), (5, 5)])
        }
    );
    assert_eq!(steps[3], Step::Detonate { cell: c(5, 5) });
    assert_eq!(
        steps[4],
        Step::Clear {
            cause: ClearCause::Blast,
            cells: cells(&[(6, 4), (6, 5), (4, 6), (5, 6), (6, 6)])
        }
    );
    assert!(matches!(steps[5], Step::Fall { .. }));
    assert!(matches!(steps[6], Step::Spawn { .. }));
    assert_eq!(score_raw(&steps), 270);
    let mut seen = Vec::new();
    for s in &steps {
        if let Step::Clear { cells, .. } = s {
            for cell in cells {
                assert!(!seen.contains(cell), "cell {cell:?} cleared twice");
                seen.push(*cell);
            }
        }
    }
}

#[test]
fn rule_r14_master_key_destroyed_without_effect() {
    let mut b = blast_board();
    b.set(c(4, 3), Some(Stone::MasterKey));
    let steps = run_wave(&mut b, &Tuning::default());
    assert_eq!(
        steps[2],
        Step::Clear {
            cause: ClearCause::Blast,
            cells: cells(&[(3, 3), (4, 3), (5, 3), (3, 5), (4, 5), (5, 5)])
        }
    );
    let detonations = steps.iter().filter(|s| matches!(s, Step::Detonate { .. })).count();
    assert_eq!(detonations, 1);
    assert_eq!(score_raw(&steps), 110);

    let mut b = blast_board();
    b.set(c(4, 3), Some(Stone::MasterKey));
    let steps = run_wave(
        &mut b,
        &Tuning {
            keylost: 7,
            ..Tuning::default()
        },
    );
    assert_eq!(score_raw(&steps), 117);
}

#[test]
fn example_e6_key_swap_with_charged_blast() {
    let mut b = base();
    b.set(c(1, 0), Some(Stone::MasterKey));
    for &(col, row) in &[(0, 0), (7, 0), (6, 1), (0, 3), (7, 3), (1, 5), (0, 6), (2, 7), (7, 7)] {
        b.set(c(col, row), Some(Stone::plain(Color::Diamond)));
    }
    b.set(c(4, 4), Some(Stone::charged(Color::Diamond)));
    let mut state = GameState::with_board(1, b, 1);
    let script = state.swap(c(0, 0), c(1, 0)).expect("legal swap");
    let steps = &script.waves[0].steps;
    assert_eq!(
        steps[0],
        Step::Unlock {
            cell: c(0, 0),
            color: Color::Diamond
        }
    );
    assert_eq!(
        steps[1],
        Step::Clear {
            cause: ClearCause::Unlock,
            cells: cells(&[
                (0, 0),
                (1, 0),
                (7, 0),
                (6, 1),
                (0, 3),
                (7, 3),
                (4, 4),
                (1, 5),
                (0, 6),
                (2, 7),
                (7, 7)
            ])
        }
    );
    assert_eq!(steps[2], Step::Detonate { cell: c(4, 4) });
    assert_eq!(
        steps[3],
        Step::Clear {
            cause: ClearCause::Blast,
            cells: cells(&[(3, 3), (4, 3), (5, 3), (3, 4), (5, 4), (3, 5), (4, 5), (5, 5)])
        }
    );
    assert_eq!(
        steps.last().unwrap(),
        &Step::Score {
            raw: 475,
            gain: 475,
            take: 475,
            haul: 475,
            chain: 1
        }
    );
}

#[test]
fn example_e7_job_two_multiplier() {
    let mut b = base();
    b.set(c(1, 0), Some(Stone::MasterKey));
    for &(col, row) in &[(0, 0), (7, 0), (0, 3), (7, 3), (0, 6), (7, 7)] {
        b.set(c(col, row), Some(Stone::plain(Color::Diamond)));
    }
    let mut state = GameState::with_board(1, b, 2);
    let script = state.swap(c(0, 0), c(1, 0)).expect("legal swap");
    assert_eq!(
        script.waves[0].steps.last().unwrap(),
        &Step::Score {
            raw: 195,
            gain: 292,
            take: 292,
            haul: 292,
            chain: 1
        }
    );
}
