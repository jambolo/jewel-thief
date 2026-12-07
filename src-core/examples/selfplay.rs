use jewel_thief_core::matching::{has_runs, match_groups};
use jewel_thief_core::moves::legal_moves;
use jewel_thief_core::script::replay;
use jewel_thief_core::specials::special_for;
use jewel_thief_core::{ClearCause, GameState, Phase, Step, Tuning};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};

const USAGE: &str = "usage: selfplay --seeds N --moves M [--specials] | selfplay --seed S --moves M --digest | selfplay --tuning";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn picker_for(seed: u64) -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(seed ^ 0x9E37_79B9_7F4A_7C15)
}

fn fail(seed: u64, k: u64, what: &str) -> ! {
    eprintln!("selfplay violation seed={seed} move={k}: {what}");
    std::process::exit(1);
}

fn clear_cells(steps: &[Step]) -> u64 {
    steps
        .iter()
        .map(|s| {
            if let Step::Clear { cells, .. } = s {
                cells.len() as u64
            } else {
                0
            }
        })
        .sum()
}

fn check_next_job(state: &mut GameState, seed: u64, k: u64) {
    let j = state.job();
    let take = state.take();
    let snap = match state.next_job() {
        Ok(s) => s,
        Err(e) => fail(seed, k, &format!("next_job failed: {e:?}")),
    };
    if state.job() != j + 1 || state.haul() != 0 || state.take() != take || state.phase() != Phase::Playing {
        fail(seed, k, "next_job fields wrong");
    }
    if !state.board().is_full() || has_runs(state.board()) || state.find_legal_move().is_none() {
        fail(seed, k, "next_job board invalid");
    }
    if snap != state.snapshot() {
        fail(seed, k, "next_job snapshot mismatch");
    }
    let again = state.clone();
    if state.next_job().is_ok() || *state != again {
        fail(seed, k, "next_job on Playing not rejected cleanly");
    }
}

#[derive(Default)]
struct Coverage {
    charged: u64,
    detonate: u64,
    keys: u64,
    activations: u64,
}

fn pick_specials(
    state: &GameState,
    legal: &[(jewel_thief_core::Cell, jewel_thief_core::Cell)],
    picker: &mut ChaCha8Rng,
) -> (jewel_thief_core::Cell, jewel_thief_core::Cell) {
    let r = picker.next_u32();
    if r.is_multiple_of(4) {
        return legal[(picker.next_u32() % legal.len() as u32) as usize];
    }
    let board = state.board();
    let keys: Vec<_> = legal
        .iter()
        .copied()
        .filter(|&(a, b)| board.get(a).is_some_and(|s| s.is_master_key()) || board.get(b).is_some_and(|s| s.is_master_key()))
        .collect();
    if !keys.is_empty() {
        return keys[(picker.next_u32() % keys.len() as u32) as usize];
    }
    let hot: Vec<_> = legal
        .iter()
        .copied()
        .filter(|&(a, b)| {
            let mut copy = *board;
            copy.swap(a, b);
            match_groups(&copy)
                .iter()
                .any(|g| special_for(g).is_some() || g.cells.iter().any(|&c| copy.get(c).is_some_and(|s| s.is_charged())))
        })
        .collect();
    if !hot.is_empty() {
        return hot[(picker.next_u32() % hot.len() as u32) as usize];
    }
    legal[(picker.next_u32() % legal.len() as u32) as usize]
}

fn check_game(seed: u64, moves: u64, specials: bool, cov: &mut Coverage) {
    let tuning = Tuning::default();
    let mut state = GameState::new(seed);
    let mut picker = picker_for(seed);
    for k in 0..moves {
        if state.phase() == Phase::GameOver {
            break;
        }
        if state.phase() == Phase::JobComplete {
            check_next_job(&mut state, seed, k);
        }
        let restored = serde_json::from_str::<GameState>(&serde_json::to_string(&state).unwrap()).unwrap();
        if restored != state {
            fail(seed, k, "serde round trip differs");
        }
        let legal = legal_moves(state.board());
        if legal.is_empty() {
            fail(seed, k, "no legal moves while not GameOver");
        }
        let (a, b) = if specials {
            pick_specials(&state, &legal, &mut picker)
        } else {
            legal[(picker.next_u32() % legal.len() as u32) as usize]
        };
        let before = *state.board();
        let job = state.job();
        let (take0, haul0, stats0) = (state.take(), state.haul(), state.stats());
        let script = match state.swap(a, b) {
            Ok(s) => s,
            Err(e) => fail(seed, k, &format!("swap failed: {e:?}")),
        };
        let mut restored = restored;
        let script2 = restored.swap(a, b);
        if !state.board().is_full() {
            fail(seed, k, "board not full");
        }
        if has_runs(state.board()) {
            fail(seed, k, "board has runs");
        }
        if replay(&before, &script) != Ok(script.snapshot.board) || script.snapshot != state.snapshot() {
            fail(seed, k, "replay or snapshot mismatch");
        }
        if script2.as_ref() != Ok(&script) || restored != state {
            fail(seed, k, "restored state diverged");
        }
        if script.waves.is_empty() {
            fail(seed, k, "script has no waves");
        }
        let (mut take, mut haul) = (take0, haul0);
        for wave in &script.waves {
            for step in &wave.steps {
                match step {
                    Step::Create { special, .. } if special.is_charged() => cov.charged += 1,
                    Step::Create { special, .. } if special.is_master_key() => cov.keys += 1,
                    Step::Detonate { .. } => cov.detonate += 1,
                    Step::Unlock { .. }
                    | Step::Clear {
                        cause: ClearCause::Keys, ..
                    } => cov.activations += 1,
                    _ => {}
                }
            }
            let scores: Vec<&Step> = wave.steps.iter().filter(|s| matches!(s, Step::Score { .. })).collect();
            if scores.len() != 1 || !matches!(wave.steps.last(), Some(Step::Score { .. })) {
                fail(seed, k, "wave must end in exactly one Score");
            }
            if let Step::Score {
                raw,
                gain,
                take: t,
                haul: h,
                chain,
            } = scores[0]
            {
                if *chain != wave.chain {
                    fail(seed, k, "score chain differs from wave chain");
                }
                if *gain != tuning.gain(*raw, job) {
                    fail(seed, k, "gain mismatch");
                }
                take += gain;
                haul += gain;
                if *t != take || *h != haul {
                    fail(seed, k, "take/haul not running sums");
                }
            }
        }
        if state.take() != take || state.haul() != haul || script.snapshot.take != take || script.snapshot.haul != haul {
            fail(seed, k, "snapshot take/haul differs from last score");
        }
        let stats = state.stats();
        if stats.take != state.take() {
            fail(seed, k, "stats.take differs");
        }
        let cleared =
            clear_cells(&script.lead) + script.waves.iter().map(|w| clear_cells(&w.steps)).sum::<u64>() + clear_cells(&script.tail);
        if stats.stones_taken != stats0.stones_taken + cleared {
            fail(seed, k, "stones_taken mismatch");
        }
        if stats.moves != stats0.moves + 1 {
            fail(seed, k, "stats.moves mismatch");
        }
        let reached = state.haul() >= state.haul_target();
        if (state.phase() == Phase::JobComplete) != reached {
            fail(seed, k, "JobComplete disagrees with haul target");
        }
        if (state.phase() == Phase::GameOver) != (!reached && state.find_legal_move().is_none()) {
            fail(seed, k, "phase disagrees with find_legal_move");
        }
        let want_tail = match state.phase() {
            Phase::JobComplete => vec![Step::JobComplete],
            Phase::GameOver => vec![Step::GameOver],
            Phase::Playing => vec![],
        };
        if script.tail != want_tail {
            fail(seed, k, "tail mismatch");
        }
    }
}

fn digest_game(seed: u64, moves: u64) -> u64 {
    let mut state = GameState::new(seed);
    let mut picker = picker_for(seed);
    for _ in 0..moves {
        if state.phase() == Phase::GameOver {
            break;
        }
        if state.phase() == Phase::JobComplete {
            state.next_job().unwrap();
        }
        let legal = legal_moves(state.board());
        if legal.is_empty() {
            break;
        }
        let (a, b) = legal[(picker.next_u32() % legal.len() as u32) as usize];
        state.swap(a, b).unwrap();
    }
    let mut h: u64 = 0xcbf29ce484222325;
    for byte in serde_json::to_string(&state).unwrap().bytes() {
        h ^= byte as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn tuning_line() -> String {
    let t = Tuning::default();
    let list = |f: &dyn Fn(u32) -> u64| (1..=4).map(|j| f(j).to_string()).collect::<Vec<_>>().join(",");
    format!(
        "tuning match={} len4={} len5={} cross={} key={}/{}/{} blast={}/{} keylost={} tip={} mult_x2={} targets={}",
        t.match_points,
        t.len4,
        t.len5,
        t.cross,
        t.key_use,
        t.key_plain,
        t.key_charged,
        t.blast_plain,
        t.blast_charged,
        t.keylost,
        t.tip,
        list(&|j| t.multiplier_x2(j)),
        list(&|j| t.haul_target(j)),
    )
}

fn num(s: Option<String>) -> u64 {
    s.and_then(|v| v.parse().ok()).unwrap_or_else(|| usage())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let (mut seeds, mut seed, mut moves, mut digest, mut tuning, mut specials) = (None, None, None, false, false, false);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seeds" if seeds.is_none() => seeds = Some(num(args.next())),
            "--seed" if seed.is_none() => seed = Some(num(args.next())),
            "--moves" if moves.is_none() => moves = Some(num(args.next())),
            "--digest" if !digest => digest = true,
            "--tuning" if !tuning => tuning = true,
            "--specials" if !specials => specials = true,
            _ => usage(),
        }
    }
    if tuning {
        if seeds.is_some() || seed.is_some() || moves.is_some() || digest || specials {
            usage();
        }
        println!("{}", tuning_line());
        return;
    }
    let moves = moves.unwrap_or_else(|| usage());
    match (seeds, seed, digest) {
        (Some(n), None, false) => {
            let mut cov = Coverage::default();
            for s in 0..n {
                check_game(s, moves, specials, &mut cov);
            }
            if specials {
                if cov.charged == 0 || cov.detonate == 0 || cov.keys == 0 || cov.activations == 0 {
                    eprintln!(
                        "selfplay violation specials coverage: charged={} detonate={} keys={} activations={}",
                        cov.charged, cov.detonate, cov.keys, cov.activations
                    );
                    std::process::exit(1);
                }
                println!("selfplay ok seeds={n} specials=yes");
            } else {
                println!("selfplay ok seeds={n}");
            }
        }
        (None, Some(s), true) if !specials => println!("{:016x}", digest_game(s, moves)),
        _ => usage(),
    }
}
