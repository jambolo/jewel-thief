//! Wave engine: match, unlock and key waves with detonation chains and scoring.

use crate::board::{Board, COLS, Cell, Color, ROWS, Stone};
use crate::matching::{MatchGroup, match_groups};
use crate::rng::GameRng;
use crate::script::{ClearCause, FallMove, Step, Wave};
use crate::specials::{placement, special_for};
use crate::tuning::Tuning;
use std::collections::VecDeque;

/// Observer called for every match group as it is cleared.
pub trait ResolveHooks {
    fn on_group(&mut self, _chain: u32, _group: &MatchGroup) {}
}

/// Hooks implementation that does nothing.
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

fn spawn_stones(board: &mut Board, rng: &mut GameRng) -> (Vec<Cell>, Vec<Color>) {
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

/// Running score totals for the current job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Totals {
    pub job: u32,
    pub take: u64,
    pub haul: u64,
}

#[derive(Clone, Copy, Default)]
struct BlastCounts {
    raw: u64,
    plain: u64,
    charged: u64,
    keys: u64,
}

type Mask = [[bool; COLS]; ROWS];

fn is_cleared(mask: &Mask, cell: Cell) -> bool {
    mask.get(usize::from(cell.row))
        .and_then(|r| r.get(usize::from(cell.col)))
        .copied()
        .unwrap_or(false)
}

fn mark(mask: &mut Mask, cell: Cell) {
    if let Some(v) = mask
        .get_mut(usize::from(cell.row))
        .and_then(|r| r.get_mut(usize::from(cell.col)))
    {
        *v = true;
    }
}

fn run_queue(board: &Board, queue: &mut VecDeque<Cell>, mask: &mut Mask, steps: &mut Vec<Step>, counts: &mut BlastCounts) {
    while let Some(center) = queue.pop_front() {
        steps.push(Step::Detonate { cell: center });
        let mut cells = Vec::new();
        let row_lo = center.row.saturating_sub(1);
        let row_hi = center.row.saturating_add(1).min(ROWS as u8 - 1);
        let col_lo = center.col.saturating_sub(1);
        let col_hi = center.col.saturating_add(1).min(COLS as u8 - 1);
        for row in row_lo..=row_hi {
            for col in col_lo..=col_hi {
                let cell = Cell::new(col, row);
                if board.get(cell).is_some() && !is_cleared(mask, cell) {
                    cells.push(cell);
                }
            }
        }
        let mut charged = Vec::new();
        for &cell in &cells {
            mark(mask, cell);
            match board.get(cell) {
                Some(Stone::Plain(_)) => counts.plain = counts.plain.saturating_add(1),
                Some(Stone::Charged(_)) => {
                    counts.charged = counts.charged.saturating_add(1);
                    charged.push(cell);
                }
                Some(Stone::MasterKey) => counts.keys = counts.keys.saturating_add(1),
                None => {}
            }
        }
        steps.push(Step::Clear {
            cause: ClearCause::Blast,
            cells,
        });
        queue.extend(charged);
    }
}

fn empty_cleared(board: &mut Board, mask: &Mask) {
    for row in 0..ROWS as u8 {
        for col in 0..COLS as u8 {
            let cell = Cell::new(col, row);
            if is_cleared(mask, cell) {
                board.set(cell, None);
            }
        }
    }
}

fn finish_wave(
    board: &mut Board,
    rng: &mut GameRng,
    tuning: &Tuning,
    totals: &mut Totals,
    chain: u32,
    mut steps: Vec<Step>,
    counts: BlastCounts,
) -> Wave {
    let moves = apply_gravity(board);
    steps.push(Step::Fall { moves });
    let (cells, colors) = spawn_stones(board, rng);
    steps.push(Step::Spawn { cells, colors });
    let raw = counts
        .raw
        .saturating_add(tuning.blast_score(counts.plain, counts.charged, counts.keys));
    let gain = tuning.gain(raw, totals.job);
    totals.take = totals.take.saturating_add(gain);
    totals.haul = totals.haul.saturating_add(gain);
    steps.push(Step::Score {
        raw,
        gain,
        take: totals.take,
        haul: totals.haul,
        chain,
    });
    Wave { chain, steps }
}

/// Resolves one match wave, or returns None when the board has no matches.
pub fn match_wave(
    board: &mut Board,
    rng: &mut GameRng,
    tuning: &Tuning,
    totals: &mut Totals,
    chain: u32,
    swap: Option<(Cell, Cell)>,
    hooks: &mut impl ResolveHooks,
) -> Option<Wave> {
    let groups = match_groups(board);
    if groups.is_empty() {
        return None;
    }
    let mut steps = Vec::new();
    let mut mask: Mask = [[false; COLS]; ROWS];
    let mut counts = BlastCounts::default();
    for group in &groups {
        hooks.on_group(chain, group);
        steps.push(Step::Clear {
            cause: ClearCause::Match,
            cells: group.cells.clone(),
        });
        for &cell in &group.cells {
            mark(&mut mask, cell);
        }
        let longest = group.runs.iter().map(Vec::len).max().unwrap_or(0);
        counts.raw = counts
            .raw
            .saturating_add(tuning.group_score(chain, longest, group.runs.len()));
    }
    let mut queue = VecDeque::new();
    for group in &groups {
        for &cell in &group.cells {
            if board.get(cell).is_some_and(|s| s.is_charged()) {
                queue.push_back(cell);
            }
        }
    }
    run_queue(board, &mut queue, &mut mask, &mut steps, &mut counts);
    empty_cleared(board, &mask);
    for group in &groups {
        if let Some(special) = special_for(group)
            && let Some(cell) = placement(group, swap)
        {
            board.set(cell, Some(special));
            steps.push(Step::Create { cell, special });
        }
    }
    Some(finish_wave(board, rng, tuning, totals, chain, steps, counts))
}

/// Resolves a master key landing on key_cell and clearing every stone of the given color.
pub fn unlock_wave(
    board: &mut Board,
    rng: &mut GameRng,
    tuning: &Tuning,
    totals: &mut Totals,
    key_cell: Cell,
    color: Color,
) -> Wave {
    let mut steps = vec![Step::Unlock { cell: key_cell, color }];
    let mut cells = Vec::new();
    let (mut plain, mut charged_n) = (0u64, 0u64);
    let mut charged = Vec::new();
    for row in 0..ROWS as u8 {
        for col in 0..COLS as u8 {
            let cell = Cell::new(col, row);
            if cell == key_cell {
                cells.push(cell);
            } else if let Some(stone) = board.get(cell)
                && stone.color() == Some(color)
            {
                cells.push(cell);
                if stone.is_charged() {
                    charged_n = charged_n.saturating_add(1);
                    charged.push(cell);
                } else {
                    plain = plain.saturating_add(1);
                }
            }
        }
    }
    let mut mask: Mask = [[false; COLS]; ROWS];
    for &cell in &cells {
        mark(&mut mask, cell);
    }
    steps.push(Step::Clear {
        cause: ClearCause::Unlock,
        cells,
    });
    let mut counts = BlastCounts {
        raw: tuning.unlock_score(plain, charged_n),
        ..BlastCounts::default()
    };
    let mut queue: VecDeque<Cell> = charged.into_iter().collect();
    run_queue(board, &mut queue, &mut mask, &mut steps, &mut counts);
    empty_cleared(board, &mask);
    finish_wave(board, rng, tuning, totals, 1, steps, counts)
}

/// Resolves two master keys swapped together, clearing every master key.
pub fn keys_wave(board: &mut Board, rng: &mut GameRng, tuning: &Tuning, totals: &mut Totals) -> Wave {
    let mut cells = Vec::new();
    for row in 0..ROWS as u8 {
        for col in 0..COLS as u8 {
            let cell = Cell::new(col, row);
            if board.get(cell).is_some_and(|s| s.is_master_key()) {
                cells.push(cell);
            }
        }
    }
    for &cell in &cells {
        board.set(cell, None);
    }
    let steps = vec![Step::Clear {
        cause: ClearCause::Keys,
        cells,
    }];
    finish_wave(
        board,
        rng,
        tuning,
        totals,
        1,
        steps,
        BlastCounts {
            raw: tuning.keys_score(),
            ..BlastCounts::default()
        },
    )
}

/// Resolves all cascading match waves until the board is stable.
pub fn resolve(
    board: &mut Board,
    rng: &mut GameRng,
    tuning: &Tuning,
    totals: &mut Totals,
    hooks: &mut impl ResolveHooks,
) -> Vec<Wave> {
    let mut waves = Vec::new();
    let mut chain: u32 = 1;
    while let Some(wave) = match_wave(board, rng, tuning, totals, chain, None, hooks) {
        waves.push(wave);
        chain = chain.saturating_add(1);
    }
    waves
}

/// Applies a legal swap to the pre-swap board and resolves every resulting wave.
pub fn resolve_swap(board: &mut Board, rng: &mut GameRng, tuning: &Tuning, totals: &mut Totals, a: Cell, b: Cell) -> Vec<Wave> {
    let sa = board.get(a);
    let sb = board.get(b);
    board.swap(a, b);
    let a_key = sa.is_some_and(|s| s.is_master_key());
    let b_key = sb.is_some_and(|s| s.is_master_key());
    let first = if a_key && b_key {
        Some(keys_wave(board, rng, tuning, totals))
    } else if let (true, Some(color)) = (a_key, sb.and_then(|s| s.color())) {
        Some(unlock_wave(board, rng, tuning, totals, b, color))
    } else if let (true, Some(color)) = (b_key, sa.and_then(|s| s.color())) {
        Some(unlock_wave(board, rng, tuning, totals, a, color))
    } else if a_key || b_key {
        None
    } else {
        match_wave(board, rng, tuning, totals, 1, Some((a, b)), &mut NoHooks)
    };
    let Some(first) = first else {
        return Vec::new();
    };
    let mut waves = vec![first];
    let mut chain: u32 = 2;
    while let Some(wave) = match_wave(board, rng, tuning, totals, chain, None, &mut NoHooks) {
        waves.push(wave);
        chain = chain.saturating_add(1);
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

    fn totals() -> Totals {
        Totals {
            job: 1,
            take: 0,
            haul: 0,
        }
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
        let waves = resolve(&mut board, &mut rng, &Tuning::default(), &mut totals(), &mut NoHooks);
        assert!(waves.is_empty());
        assert_eq!(board, orig);
        assert_eq!(rng, rng0);
    }

    #[test]
    fn first_wave_is_predictable() {
        let mut board = board_with(&[(0, 7), (1, 7), (2, 7)]);
        let mut rng = GameRng::from_seed(7);
        let mut probe = rng.clone();
        let waves = resolve(&mut board, &mut rng, &Tuning::default(), &mut totals(), &mut NoHooks);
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
                cause: ClearCause::Match,
                cells: vec![Cell::new(0, 7), Cell::new(1, 7), Cell::new(2, 7)],
            },
            Step::Fall { moves },
            Step::Spawn {
                cells: vec![Cell::new(0, 0), Cell::new(1, 0), Cell::new(2, 0)],
                colors,
            },
            Step::Score {
                raw: 10,
                gain: 10,
                take: 10,
                haul: 10,
                chain: 1,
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
            let waves = resolve(&mut board, &mut rng, &Tuning::default(), &mut totals(), &mut NoHooks);
            assert!(board.is_full());
            assert!(!has_runs(&board));
            for (i, w) in waves.iter().enumerate() {
                assert_eq!(w.chain, i as u32 + 1);
                let n = w.steps.len();
                assert!(matches!(w.steps[n - 1], Step::Score { chain, .. } if chain == w.chain));
                assert!(matches!(w.steps[n - 3], Step::Fall { .. }));
                let creates = w.steps.iter().filter(|s| matches!(s, Step::Create { .. })).count();
                let cleared: usize = w
                    .steps
                    .iter()
                    .map(|s| if let Step::Clear { cells, .. } = s { cells.len() } else { 0 })
                    .sum();
                match &w.steps[n - 2] {
                    Step::Spawn { cells, colors } => {
                        assert_eq!(cells.len(), cleared - creates);
                        assert_eq!(colors.len(), cleared - creates);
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
        let waves = resolve(&mut board, &mut rng, &Tuning::default(), &mut totals(), &mut NoHooks);
        let clears: Vec<&Step> = waves[0].steps.iter().filter(|s| matches!(s, Step::Clear { .. })).collect();
        assert_eq!(clears.len(), 1);
        match clears[0] {
            Step::Clear { cells, .. } => assert_eq!(cells.len(), 5),
            _ => unreachable!(),
        }
    }

    #[test]
    fn two_runs_two_clears_in_order() {
        let mut board = board_with(&[(5, 0), (5, 1), (5, 2), (0, 6), (1, 6), (2, 6)]);
        let mut rng = GameRng::from_seed(3);
        let waves = resolve(&mut board, &mut rng, &Tuning::default(), &mut totals(), &mut NoHooks);
        let firsts: Vec<Cell> = waves[0]
            .steps
            .iter()
            .filter_map(|s| {
                if let Step::Clear { cells, .. } = s {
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
        let waves = resolve(&mut board, &mut rng, &Tuning::default(), &mut totals(), &mut counter);
        let clears: usize = waves
            .iter()
            .map(|w| {
                w.steps
                    .iter()
                    .filter(|s| {
                        matches!(
                            s,
                            Step::Clear {
                                cause: ClearCause::Match,
                                ..
                            }
                        )
                    })
                    .count()
            })
            .sum();
        assert_eq!(counter.calls.len(), clears);
        assert_eq!(counter.calls.first(), Some(&1));
    }

    #[test]
    fn deterministic() {
        let run = || {
            let mut board = board_with(&[(0, 7), (1, 7), (2, 7)]);
            let mut rng = GameRng::from_seed(42);
            let waves = resolve(&mut board, &mut rng, &Tuning::default(), &mut totals(), &mut NoHooks);
            (waves, board)
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn four_run_creates_charged_stone() {
        let mut board = board_with(&[(0, 7), (1, 7), (2, 7), (3, 7)]);
        let mut rng = GameRng::from_seed(5);
        let mut t = totals();
        let wave = match_wave(&mut board, &mut rng, &Tuning::default(), &mut t, 2, None, &mut NoHooks).unwrap();
        assert_eq!(wave.chain, 2);
        assert_eq!(wave.steps.len(), 5);
        assert_eq!(
            wave.steps[0],
            Step::Clear {
                cause: ClearCause::Match,
                cells: (0..4).map(|c| Cell::new(c, 7)).collect(),
            }
        );
        assert_eq!(
            wave.steps[1],
            Step::Create {
                cell: Cell::new(1, 7),
                special: Stone::charged(Color::Diamond),
            }
        );
        assert!(matches!(wave.steps[2], Step::Fall { .. }));
        assert!(matches!(wave.steps[3], Step::Spawn { .. }));
        assert_eq!(
            wave.steps[4],
            Step::Score {
                raw: 30,
                gain: 30,
                take: 30,
                haul: 30,
                chain: 2
            }
        );
    }

    #[test]
    fn totals_accumulate_across_waves() {
        for seed in 0..20u64 {
            let mut board = board_with(&[(0, 7), (1, 7), (2, 7), (4, 3), (4, 4), (4, 5)]);
            let mut rng = GameRng::from_seed(seed);
            let mut t = totals();
            let waves = resolve(&mut board, &mut rng, &Tuning::default(), &mut t, &mut NoHooks);
            let mut prev = 0u64;
            for w in &waves {
                match w.steps.last() {
                    Some(Step::Score { gain, take, haul, .. }) => {
                        assert_eq!(*take, prev + gain);
                        assert_eq!(*haul, *take);
                        prev = *take;
                    }
                    _ => panic!("last step must be score"),
                }
            }
            assert_eq!(t.take, prev);
        }
    }
}
