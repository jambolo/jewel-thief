use super::*;
use crate::board::{Color, Stone, StoneKind};
use crate::matching::has_runs;

fn score_gains(script: &MoveScript) -> u64 {
    script
        .waves
        .iter()
        .flat_map(|w| w.steps.iter())
        .map(|s| if let Step::Score { gain, .. } = s { *gain } else { 0 })
        .sum()
}

#[derive(Default)]
struct Sums {
    moves: u32,
    stones: u64,
    charged: u32,
    keys: u32,
    chain: u32,
}

impl Sums {
    fn add(&mut self, script: &MoveScript) {
        self.moves += 1;
        self.chain = self.chain.max(script.waves.len() as u32);
        for step in script.waves.iter().flat_map(|w| w.steps.iter()) {
            match step {
                Step::Clear { cells, .. } => self.stones += cells.len() as u64,
                Step::Create { special, .. } => {
                    if special.is_master_key() {
                        self.keys += 1;
                    } else if special.is_charged() {
                        self.charged += 1;
                    }
                }
                _ => {}
            }
        }
    }

    fn check(&self, stats: Stats) {
        assert_eq!(stats.moves, self.moves);
        assert_eq!(stats.stones_taken, self.stones);
        assert_eq!(stats.charged_made, self.charged);
        assert_eq!(stats.keys_made, self.keys);
        assert_eq!(stats.longest_chain, self.chain);
    }
}

#[test]
fn rule_r17_job_complete_on_target() {
    let mut s = GameState::new(11);
    s.haul = s.haul_target() - 1;
    let (a, b) = s.find_legal_move().unwrap();
    let script = s.swap(a, b).unwrap();
    assert_eq!(s.phase(), Phase::JobComplete);
    assert_eq!(script.tail, vec![Step::JobComplete]);
    assert_eq!(script.snapshot.phase, Phase::JobComplete);
    assert_eq!(s.stats().jobs_completed, 1);
    assert_eq!(s.haul(), 499 + score_gains(&script));
    assert_eq!(
        phase_after_move(500, 500, || panic!("game-over check ran")),
        Phase::JobComplete
    );
    assert_eq!(phase_after_move(900, 500, || false), Phase::JobComplete);
}

#[test]
fn rule_r18_game_over_check() {
    assert_eq!(phase_after_move(499, 500, || false), Phase::GameOver);
    assert_eq!(phase_after_move(499, 500, || true), Phase::Playing);
    let mut s = GameState::new(21);
    for _ in 0..40 {
        if s.phase() != Phase::Playing {
            break;
        }
        let (a, b) = s.find_legal_move().unwrap();
        let script = s.swap(a, b).unwrap();
        if s.phase() == Phase::JobComplete {
            break;
        }
        let over = s.phase() == Phase::GameOver;
        assert_eq!(over, s.find_legal_move().is_none());
        if over {
            assert_eq!(script.tail, vec![Step::GameOver]);
        } else {
            assert!(script.tail.is_empty());
        }
    }
}

#[test]
fn rule_r19_next_job() {
    let mut s = GameState::new(5);
    s.phase = Phase::JobComplete;
    s.job = 2;
    s.haul = 1200;
    s.stats.take = 1500;
    s.board.set(Cell::new(0, 0), Some(Stone::MasterKey));
    s.board.set(Cell::new(1, 0), Some(Stone::charged(Color::Ruby)));
    let mut rng = s.rng.clone();
    let expected = generate_board(&mut rng);
    let snap = s.next_job().unwrap();
    assert_eq!(*s.board(), expected);
    assert_eq!(*s.rng(), rng);
    assert_eq!(s.job(), 3);
    assert_eq!(s.haul(), 0);
    assert_eq!(s.take(), 1500);
    assert_eq!(s.phase(), Phase::Playing);
    assert_eq!(snap, s.snapshot());
    assert_eq!(snap.haul_target, 1600);
    for row in 0..8 {
        for col in 0..8 {
            let stone = s.board().get(Cell::new(col, row)).expect("cell filled");
            assert_eq!(stone.kind(), StoneKind::Plain);
        }
    }
    assert!(!has_runs(s.board()));
    assert!(s.find_legal_move().is_some());
}

#[test]
fn rule_r20_phase_errors() {
    for phase in [Phase::JobComplete, Phase::GameOver] {
        let mut s = GameState::new(4);
        s.phase = phase;
        let before = s.clone();
        let a = Cell::new(0, 0);
        let b = Cell::new(1, 0);
        assert_eq!(s.swap(a, b).unwrap_err(), SwapError::NotPlaying);
        assert_eq!(s, before);
        assert_eq!(s.tip_off().unwrap_err(), ActionError::NotPlaying);
        assert_eq!(s, before);
    }
    for phase in [Phase::Playing, Phase::GameOver] {
        let mut s = GameState::new(4);
        s.phase = phase;
        let before = s.clone();
        assert_eq!(s.next_job().unwrap_err(), ActionError::NotJobComplete);
        assert_eq!(s, before);
    }
}

#[test]
fn rule_r21_tip_off() {
    let costs: Vec<u64> = (1..=4).map(|j| tip_cost(&Tuning::default(), j)).collect();
    assert_eq!(costs, vec![50, 75, 100, 125]);
    let mut s = GameState::new(3);
    s.job = 3;
    s.stats.take = 500;
    s.haul = 30;
    let mv = s.find_legal_move().unwrap();
    let board = *s.board();
    assert_eq!(
        s.tip_off(),
        Ok(TipOff {
            a: mv.0,
            b: mv.1,
            cost: 100
        })
    );
    assert_eq!(s.take(), 400);
    assert_eq!(s.haul(), 0);
    assert_eq!(*s.board(), board);
    assert_eq!(s.phase(), Phase::Playing);
    assert_eq!(s.stats().moves, 0);

    let mut s = GameState::new(3);
    s.job = 1;
    s.stats.take = 20;
    s.haul = 70;
    let t = s.tip_off().unwrap();
    assert_eq!(t.cost, 50);
    assert_eq!(s.take(), 0);
    assert_eq!(s.haul(), 20);
}

#[test]
fn rule_r22_hint() {
    let s = GameState::new(9);
    let before = s.clone();
    assert_eq!(s.hint(), s.find_legal_move());
    assert!(s.hint().is_some());
    assert_eq!(s, before);
}

#[test]
fn rule_r23_stats() {
    let mut rows = [[Color::Ruby; 8]; 8];
    for (row, r) in rows.iter_mut().enumerate() {
        for (col, c) in r.iter_mut().enumerate() {
            *c = Color::ALL[(col + row) % 3];
        }
    }
    let mut board = Board::from_colors(rows);
    for (c, r) in [(0, 7), (1, 7), (3, 7), (2, 6)] {
        board.set(Cell::new(c, r), Some(Stone::plain(Color::Diamond)));
    }
    let mut s = GameState::with_board(1, board, 1);
    s.set_time_played_ms(1234);
    let script = s.swap(Cell::new(2, 6), Cell::new(2, 7)).unwrap();
    assert!(script.waves[0].steps.contains(&Step::Create {
        cell: Cell::new(2, 7),
        special: Stone::charged(Color::Diamond)
    }));
    let mut sums = Sums::default();
    sums.add(&script);
    assert_eq!(sums.moves, 1);
    assert!(sums.charged >= 1);
    sums.check(s.stats());
    assert_eq!(s.stats().take, s.take());
    assert_eq!(s.stats().time_played_ms, 1234);
    assert_eq!(script.snapshot.stats, s.stats());

    let mut s = GameState::new(11);
    s.set_time_played_ms(77);
    let mut sums = Sums::default();
    for _ in 0..20 {
        if s.phase() != Phase::Playing {
            break;
        }
        let (a, b) = s.find_legal_move().unwrap();
        let script = s.swap(a, b).unwrap();
        sums.add(&script);
    }
    sums.check(s.stats());
    assert_eq!(s.stats().take, s.take());
    assert_eq!(s.stats().time_played_ms, 77);
}

#[test]
fn rule_r25_serialization() {
    assert_eq!(serde_json::to_string(&Phase::JobComplete).unwrap(), "\"jobComplete\"");
    assert_eq!(
        serde_json::to_string(&Stats::default()).unwrap(),
        r#"{"moves":0,"take":0,"jobsCompleted":0,"stonesTaken":0,"longestChain":0,"chargedMade":0,"keysMade":0,"timePlayedMs":0}"#
    );
    let mut s = GameState::new(1);
    s.job = 2;
    s.haul = 7;
    s.stats.take = 9;
    s.set_time_played_ms(5);
    let snap = s.snapshot();
    let v = serde_json::to_value(&snap).unwrap();
    assert_eq!(v["job"], 2);
    assert_eq!(v["take"], 9);
    assert_eq!(v["haul"], 7);
    assert_eq!(v["haulTarget"], 975);
    assert_eq!(v["phase"], "playing");
    assert_eq!(v["stats"]["take"], 9);
    assert_eq!(v["stats"]["timePlayedMs"], 5);
    assert_eq!(v["seed"], 1);
    assert!(v["board"]["rows"].is_array());
    let back: Snapshot = serde_json::from_value(v).unwrap();
    assert_eq!(back, snap);
}
