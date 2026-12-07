use jewel_thief_core::resolve::match_wave;
use jewel_thief_core::{Board, Cell, Color, GameRng, NoHooks, Step, Stone, Totals, Tuning};

fn base() -> Board {
    let mut colors = [[Color::Ruby; 8]; 8];
    for (row, line) in colors.iter_mut().enumerate() {
        for (col, c) in line.iter_mut().enumerate() {
            *c = Color::ALL[(col + row) % 3];
        }
    }
    Board::from_colors(colors)
}

fn score(cells: &[(u8, u8)], chain: u32, totals: Totals) -> Step {
    let mut board = base();
    for &(col, row) in cells {
        board.set(Cell::new(col, row), Some(Stone::plain(Color::Diamond)));
    }
    let mut rng = GameRng::from_seed(1);
    let tuning = Tuning::default();
    let mut totals = totals;
    let wave = match_wave(&mut board, &mut rng, &tuning, &mut totals, chain, None, &mut NoHooks).expect("wave");
    wave.steps.last().cloned().expect("last step")
}

fn fresh() -> Totals {
    Totals {
        job: 1,
        take: 0,
        haul: 0,
    }
}

fn expect(raw: u64, take: u64, haul: u64, chain: u32) -> Step {
    Step::Score {
        raw,
        gain: raw,
        take,
        haul,
        chain,
    }
}

const RUN3: [(u8, u8); 3] = [(2, 4), (3, 4), (4, 4)];

#[test]
fn example_e1_run_of_three_chain_one() {
    assert_eq!(score(&RUN3, 1, fresh()), expect(10, 10, 10, 1));
}

#[test]
fn example_e2_run_of_four_chain_one() {
    let c = [(2, 4), (3, 4), (4, 4), (5, 4)];
    assert_eq!(score(&c, 1, fresh()), expect(20, 20, 20, 1));
}

#[test]
fn example_e3_run_of_five_chain_one() {
    let c = [(1, 4), (2, 4), (3, 4), (4, 4), (5, 4)];
    assert_eq!(score(&c, 1, fresh()), expect(30, 30, 30, 1));
}

#[test]
fn example_e4_l_shape_chain_two() {
    let c = [(0, 5), (0, 6), (0, 7), (1, 7), (2, 7)];
    assert_eq!(score(&c, 2, fresh()), expect(30, 30, 30, 2));
}

#[test]
fn rule_r11_chain_three_run_of_three() {
    assert_eq!(score(&RUN3, 3, fresh()), expect(30, 30, 30, 3));
}

#[test]
fn rule_r11_t_shape_chain_one() {
    let c = [(2, 2), (3, 2), (4, 2), (3, 3), (3, 4)];
    assert_eq!(score(&c, 1, fresh()), expect(20, 20, 20, 1));
}

#[test]
fn rule_r11_single_bonus_for_crossing_five_run() {
    let c = [(1, 4), (2, 4), (3, 4), (4, 4), (5, 4), (3, 2), (3, 3)];
    assert_eq!(score(&c, 2, fresh()), expect(40, 40, 40, 2));
}

#[test]
fn rule_r11_separate_groups_add_up() {
    let c = [(0, 1), (1, 1), (2, 1), (5, 6), (6, 6), (7, 6)];
    assert_eq!(score(&c, 1, fresh()), expect(20, 20, 20, 1));
}

#[test]
fn rule_r11_totals_accumulate() {
    let t = Totals {
        job: 1,
        take: 5,
        haul: 7,
    };
    assert_eq!(score(&RUN3, 1, t), expect(10, 15, 17, 1));
}
