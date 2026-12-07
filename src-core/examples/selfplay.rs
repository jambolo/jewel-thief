use jewel_thief_core::matching::has_runs;
use jewel_thief_core::moves::legal_moves;
use jewel_thief_core::script::replay;
use jewel_thief_core::{GameState, Phase};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};

const USAGE: &str = "usage: selfplay --seeds N --moves M | selfplay --seed S --moves M --digest";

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

fn check_game(seed: u64, moves: u64) {
    let mut state = GameState::new(seed);
    let mut picker = picker_for(seed);
    for k in 0..moves {
        if state.phase() == Phase::GameOver {
            break;
        }
        let restored = serde_json::from_str::<GameState>(&serde_json::to_string(&state).unwrap()).unwrap();
        if restored != state {
            fail(seed, k, "serde round trip differs");
        }
        let legal = legal_moves(state.board());
        if legal.is_empty() {
            fail(seed, k, "no legal moves while not GameOver");
        }
        let (a, b) = legal[(picker.next_u32() % legal.len() as u32) as usize];
        let before = *state.board();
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
        if (state.phase() == Phase::GameOver) != state.find_legal_move().is_none() {
            fail(seed, k, "phase disagrees with find_legal_move");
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
        let legal = legal_moves(state.board());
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

fn num(s: Option<String>) -> u64 {
    s.and_then(|v| v.parse().ok()).unwrap_or_else(|| usage())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let (mut seeds, mut seed, mut moves, mut digest) = (None, None, None, false);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seeds" if seeds.is_none() => seeds = Some(num(args.next())),
            "--seed" if seed.is_none() => seed = Some(num(args.next())),
            "--moves" if moves.is_none() => moves = Some(num(args.next())),
            "--digest" if !digest => digest = true,
            _ => usage(),
        }
    }
    let moves = moves.unwrap_or_else(|| usage());
    match (seeds, seed, digest) {
        (Some(n), None, false) => {
            for s in 0..n {
                check_game(s, moves);
            }
            println!("selfplay ok seeds={n}");
        }
        (None, Some(s), true) => println!("{:016x}", digest_game(s, moves)),
        _ => usage(),
    }
}
