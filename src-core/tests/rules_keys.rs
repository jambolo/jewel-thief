//! Rules R06, R07, R12 (master keys) and R24 (script contract).

use jewel_thief_core::script::replay;
use jewel_thief_core::{Board, Cell, ClearCause, Color, GameState, MoveScript, Step, Stone};

fn base() -> Board {
    let mut colors = [[Color::Ruby; 8]; 8];
    for (row, line) in colors.iter_mut().enumerate() {
        for (col, v) in line.iter_mut().enumerate() {
            *v = Color::ALL[(col + row) % 3];
        }
    }
    Board::from_colors(colors)
}

fn c(col: u8, row: u8) -> Cell {
    Cell::new(col, row)
}

fn run(board: Board, a: Cell, b: Cell) -> (Board, GameState, MoveScript) {
    let before = board;
    let mut state = GameState::with_board(1, board, 1);
    let script = state.swap(a, b).expect("swap should be accepted");
    (before, state, script)
}

fn r06_setup() -> Board {
    let mut b = base();
    b.set(c(3, 3), Some(Stone::MasterKey));
    b.set(c(3, 2), Some(Stone::plain(Color::Diamond)));
    b.set(c(0, 0), Some(Stone::plain(Color::Diamond)));
    b.set(c(6, 6), Some(Stone::charged(Color::Diamond)));
    b
}

fn r07_setup() -> Board {
    let mut b = base();
    for (x, y) in [(3, 3), (4, 3), (6, 6)] {
        b.set(c(x, y), Some(Stone::MasterKey));
    }
    b
}

fn assert_contract(before: &Board, state: &GameState, script: &MoveScript) {
    let mut last_take = None;
    for (i, wave) in script.waves.iter().enumerate() {
        assert_eq!(wave.chain, i as u32 + 1);
        let scores: Vec<&Step> = wave.steps.iter().filter(|s| matches!(s, Step::Score { .. })).collect();
        assert_eq!(scores.len(), 1, "wave {} must have exactly one Score", i + 1);
        match wave.steps.last().unwrap() {
            Step::Score { chain, take, .. } => {
                assert_eq!(*chain, wave.chain);
                last_take = Some(*take);
            }
            other => panic!("last step is not Score: {other:?}"),
        }
        for step in &wave.steps {
            if let Step::Clear { cause, .. } = step {
                assert!(matches!(
                    cause,
                    ClearCause::Match | ClearCause::Blast | ClearCause::Unlock | ClearCause::Keys
                ));
                let v = serde_json::to_value(step).unwrap();
                assert!(v.get("cause").is_some());
            }
        }
    }
    assert_eq!(replay(before, script), Ok(script.snapshot.board));
    assert_eq!(last_take, Some(state.take()));
}

#[test]
fn rule_r06_unlock_clears_color_and_blasts_charged() {
    let (before, state, script) = run(r06_setup(), c(3, 2), c(3, 3));
    let steps = &script.waves[0].steps;
    assert_eq!(
        steps[0],
        Step::Unlock {
            cell: c(3, 2),
            color: Color::Diamond
        }
    );
    assert_eq!(
        steps[1],
        Step::Clear {
            cause: ClearCause::Unlock,
            cells: vec![c(0, 0), c(3, 2), c(3, 3), c(6, 6)]
        }
    );
    assert_eq!(steps[2], Step::Detonate { cell: c(6, 6) });
    let ring = vec![c(5, 5), c(6, 5), c(7, 5), c(5, 6), c(7, 6), c(5, 7), c(6, 7), c(7, 7)];
    assert_eq!(
        steps[3],
        Step::Clear {
            cause: ClearCause::Blast,
            cells: ring
        }
    );
    assert!(matches!(steps[4], Step::Fall { .. }));
    assert!(matches!(steps[5], Step::Spawn { .. }));
    assert_eq!(
        steps[6],
        Step::Score {
            raw: 335,
            gain: 335,
            take: 335,
            haul: 335,
            chain: 1
        }
    );
    assert!(!steps.iter().any(|s| matches!(
        s,
        Step::Create { .. }
            | Step::Clear {
                cause: ClearCause::Match,
                ..
            }
    )));
    assert_eq!(script.lead, vec![Step::Swap { a: c(3, 2), b: c(3, 3) }]);
    assert_contract(&before, &state, &script);
}

#[test]
fn rule_r07_key_key_clears_all_keys() {
    let (before, state, script) = run(r07_setup(), c(3, 3), c(4, 3));
    let steps = &script.waves[0].steps;
    assert_eq!(steps.len(), 4);
    assert_eq!(
        steps[0],
        Step::Clear {
            cause: ClearCause::Keys,
            cells: vec![c(3, 3), c(4, 3), c(6, 6)]
        }
    );
    assert!(matches!(steps[1], Step::Fall { .. }));
    assert!(matches!(steps[2], Step::Spawn { .. }));
    assert_eq!(
        steps[3],
        Step::Score {
            raw: 75,
            gain: 75,
            take: 75,
            haul: 75,
            chain: 1
        }
    );
    assert_contract(&before, &state, &script);
}

#[test]
fn rule_r12_unlock_score_counts_cleared_plain_stones() {
    let mut b = base();
    b.set(c(3, 3), Some(Stone::MasterKey));
    for (x, y) in [(3, 2), (0, 0), (7, 7)] {
        b.set(c(x, y), Some(Stone::plain(Color::Diamond)));
    }
    let (_, _, script) = run(b, c(3, 2), c(3, 3));
    match script.waves[0].steps.last().unwrap() {
        Step::Score { raw, chain, .. } => {
            assert_eq!(*raw, 135);
            assert_eq!(*chain, 1);
        }
        other => panic!("expected Score, got {other:?}"),
    }
}

#[test]
fn rule_r12_key_key_scores_flat_75() {
    let (_, _, script) = run(r07_setup(), c(3, 3), c(4, 3));
    match script.waves[0].steps.last().unwrap() {
        Step::Score { raw, .. } => assert_eq!(*raw, 75),
        other => panic!("expected Score, got {other:?}"),
    }
}

#[test]
fn rule_r24_match_wave_order_and_contract() {
    let mut b = base();
    for (x, y) in [(2, 7), (3, 7), (5, 7)] {
        b.set(c(x, y), Some(Stone::plain(Color::Diamond)));
    }
    b.set(c(4, 6), Some(Stone::charged(Color::Diamond)));
    let (before, state, script) = run(b, c(4, 6), c(4, 7));
    assert_eq!(script.lead, vec![Step::Swap { a: c(4, 6), b: c(4, 7) }]);
    let steps = &script.waves[0].steps;
    assert_eq!(
        steps[0],
        Step::Clear {
            cause: ClearCause::Match,
            cells: vec![c(2, 7), c(3, 7), c(4, 7), c(5, 7)]
        }
    );
    assert_eq!(steps[1], Step::Detonate { cell: c(4, 7) });
    assert_eq!(
        steps[2],
        Step::Clear {
            cause: ClearCause::Blast,
            cells: vec![c(3, 6), c(4, 6), c(5, 6)]
        }
    );
    assert_eq!(
        steps[3],
        Step::Create {
            cell: c(4, 7),
            special: Stone::charged(Color::Diamond)
        }
    );
    assert!(matches!(steps[4], Step::Fall { .. }));
    assert!(matches!(steps[5], Step::Spawn { .. }));
    assert_eq!(
        steps[6],
        Step::Score {
            raw: 80,
            gain: 80,
            take: 80,
            haul: 80,
            chain: 1
        }
    );
    assert_contract(&before, &state, &script);
}

#[test]
fn rule_r24_contract_holds_for_key_swaps() {
    let (before, state, script) = run(r06_setup(), c(3, 2), c(3, 3));
    assert_contract(&before, &state, &script);
    let (before, state, script) = run(r07_setup(), c(3, 3), c(4, 3));
    assert_contract(&before, &state, &script);
}
