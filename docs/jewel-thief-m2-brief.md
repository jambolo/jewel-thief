# jewel-thief-m2 — Brief

## Goal
Complete the game rules in the `jewel-thief-core` crate (`src-core/`): charged stones, master keys, per-wave scoring, take/haul/job progression with `jobComplete`, tip-off and free hint, per-game stats, extended move script and snapshot, and selfplay `--specials` / `--tuning` — every number in one `Tuning` struct, every rule proven by a worked-example unit test.

## Context

### Repository facts (read at commit b35cc42; line numbers not used — re-read live source)
- Repo root: `/home/john/projects/jewel-thief`. Cargo workspace (`Cargo.toml`): members `src-core`, `src-tauri`. Edition 2024.
- `src-core/Cargo.toml`: package `jewel-thief-core`; deps `rand_chacha = { version = "0.9", features = ["serde"] }`, `serde = { version = "1", features = ["derive"] }`; dev-dep `serde_json = "1"`. No new dependencies needed.
- `src-tauri/src/main.rs` uses only `jewel_thief_core::greeting` — core API changes do not affect it.
- `src-core/src/lib.rs`: `#![forbid(unsafe_code)]`; modules `board game generate matching moves resolve rng script`; re-exports `Board, COLS, Cell, Color, ROWS, Stone, StoneKind, Counters, GameState, Phase, Snapshot, SwapError, MatchGroup, NoHooks, ResolveHooks, GameRng, FallMove, MoveScript, ReplayError, Step, Wave`; `greeting()` + 2 tests (keep).
- No `HashMap`/`HashSet` anywhere in `src-core` today.

### Module facts (M1 state)
- `board.rs`: `COLS = ROWS = 8`. `Color` = Ruby, Sapphire, Emerald, Topaz, Amethyst, Aquamarine, Diamond (`Color::ALL`, serde camelCase). `StoneKind { Plain }`. `Stone { color: Color, kind: StoneKind }`, `Stone::plain(color)`; JSON `{"color":"ruby","kind":"plain"}` (asserted by test `serde_json_shapes`). `Cell { col: u8, row: u8 }`, JSON `{"col":1,"row":2}`; `Ord` is row-major (row, then col); `in_bounds`, `is_adjacent`. Row 0 = top, row 7 = bottom (gravity moves stones to higher row index). `Board` (Copy) — `empty`, `get(cell) -> Option<Stone>`, `set(cell, Option<Stone>)`, `swap(a,b)`, `is_full`, `from_colors([[Color;8];8])` (indexed `[row][col]`). Out-of-bounds get/set/swap are safe no-ops.
- `matching.rs`: `find_runs(board) -> Vec<Vec<Cell>>` — every maximal same-color run of length >= 3, all horizontal runs (rows top→bottom, cells left→right) then all vertical runs (cols left→right, cells top→bottom). `match_groups(board) -> Vec<MatchGroup>` — merges same-color runs sharing a cell; `MatchGroup { color, cells }`, cells sorted row-major + dedup, groups sorted by first cell. Group carries NO run information today. `has_runs(board) -> bool`.
- `moves.rs`: `is_legal_swap(board, a, b)` — in bounds, adjacent, both occupied, and after swapping a run of >= 3 passes through `a` or `b`. `legal_moves(board)` — all legal swaps, scan rows 0..8 then cols 0..8, candidate (cell, right) before (cell, down). `find_legal_move(board)` — first of that order.
- `generate.rs`: `generate_board(rng) -> Board` — fills row-major with `rng.next_color()`, rejecting colors that would form a run; retries whole board until `find_legal_move` is `Some`. Plain stones only.
- `rng.rs`: `GameRng(ChaCha8Rng)`, serde transparent; `from_seed(u64)`, `next_color()`.
- `resolve.rs`: `resolve(board, rng, hooks: &mut impl ResolveHooks) -> Vec<Wave>`. Loop with chain = 1, 2, ...: `match_groups`; if empty stop; per group (group order) `hooks.on_group(chain, group)` and push `Step::Clear { cells }`; clear all group cells; `apply_gravity` → always push `Step::Fall { moves }` (column 0..8, rows bottom→top, may be empty); `spawn_stones` → always push `Step::Spawn { cells, colors }` (empty cells col-major: col 0..8, row 0..8, one `next_color()` each). `ResolveHooks::on_group` default no-op; `NoHooks`.
- `script.rs`: `Step` serde `#[serde(tag = "kind", rename_all = "camelCase")]`: `Swap{a,b}`, `Revert{a,b}`, `Clear{cells}`, `Fall{moves: Vec<FallMove{from,to}>}`, `Spawn{cells, colors}`, `GameOver`. `Wave { chain: u32, steps }`. `MoveScript { lead, waves, tail, snapshot: Snapshot }`. `replay(before: &Board, script) -> Result<Board, ReplayError>` applies lead, waves, tail; `ReplayError` = OutOfBounds, ClearEmpty, FallFromEmpty, FallOntoOccupied, SpawnOntoOccupied, SpawnLengthMismatch (Display + Error). Spawn places `Stone::plain`.
- `game.rs`: `Phase { Playing, GameOver }` (camelCase). `Counters { moves, longest_chain, stones_cleared }` (u32, camelCase). `Snapshot { board, phase, seed, counters }` (camelCase). `GameState { board, rng, seed, phase, counters }` (serde, PartialEq). `GameState::new(seed)` → `generate_board`. `swap(a, b) -> Result<MoveScript, SwapError>`: `NotPlaying` if phase ≠ Playing, `OutOfBounds`, `NotAdjacent` (error ⇒ state unchanged); not `is_legal_swap` ⇒ `Ok` with `lead = [Swap, Revert]`, no waves, empty tail, state unchanged; legal ⇒ board.swap, `resolve`, counters (moves+1, longest_chain = max(waves.len()), stones_cleared += cleared cells), then if `find_legal_move` is None ⇒ phase GameOver + tail `[GameOver]`; `lead = [Swap]`. Accessors `find_legal_move, snapshot, board, rng, seed, phase, counters`. `SwapError` has Display + Error.
- `examples/selfplay.rs`: args `--seeds N --moves M` (check mode) | `--seed S --moves M --digest`; anything else → usage on stderr, exit 2. Move picker `ChaCha8Rng::seed_from_u64(seed ^ 0x9E37_79B9_7F4A_7C15)`, picks `legal[next_u32() % len]` from `legal_moves`. Check mode per move: serde round trip equal, legal moves non-empty while playing, board full, no runs, `replay(before, script) == snapshot.board`, `script.snapshot == state.snapshot()`, restored clone produces identical script and state, `GameOver ⇔ find_legal_move().is_none()`; violation → `selfplay violation seed=.. move=..: ..` on stderr, exit 1; success prints `selfplay ok seeds=N`. Digest = FNV-1a 64 over `serde_json::to_string(&state)`, printed `{:016x}`.
- M1 tests that assert old shapes (e.g. `resolve::tests::final_invariants_hold` requires Fall then Spawn as the last two steps; `script::tests` build `Step::Clear { cells }` and `Snapshot { .., counters }`; `game::tests::counters_json`) must be UPDATED to the new contract, never deleted wholesale.

### Commands (run from repo root)
- Format: `cargo fmt --all -- --config max_width=132`; check: `cargo fmt --all --check -- --config max_width=132`. The repo has no rustfmt.toml; the max_width 132 comes from `/home/john/projects/rustfmt.toml`, which rustfmt only finds for checkouts under `/home/john/projects`. A checkout elsewhere MUST pass `--config max_width=132` or rustfmt reformats existing code at width 100.
- Lint: `cargo clippy -p jewel-thief-core --all-targets -- -D warnings`
- Test: `cargo test -p jewel-thief-core`; filtered: `cargo test -p jewel-thief-core <name-substring>`
- Selfplay: `cargo run -q -p jewel-thief-core --example selfplay -- <args>` (debug build; 200 seeds × 300 moves took ~5.5 s at M1).

### Rules (canonical for this milestone; Q-numbers = project open questions, interim choices)

#### Stones
- Plain stone: has a color.
- Charged stone: has a color; matches normally (part of runs like a plain stone of its color).
- Master key: colorless; never part of a run; breaks a run like an empty cell does for matching.

#### Special creation (per match group, at most one special)
- Master key if any run in the group has length >= 5 (precedence over charged, incl. a 5+ run crossing another run).
- Else charged stone (group's color) if any run has length exactly 4, or the group has >= 2 runs (L/T/+ — runs of the same color sharing a cell).
- Else nothing.
- Placement cell (Q11), one function:
  - Player's wave (c = 1 of a normal swap `swap(a, b)`): `b` (destination of the stone that was at `a`) if `b` is in the group; else `a` if `a` is in the group; else the cascade rule.
  - Cascade waves (c >= 2): if the group has >= 2 runs, the intersection cell (two runs sharing a cell; several ⇒ the smallest in `Cell` order); else the run's middle cell.
  - Middle cell of a run with cells sorted row-major, length L (0-based index): row run ⇒ index `(L-1)/2` (left of the two middles when L is even); column run ⇒ index `L/2` (lower — larger row — of the two middles when L is even). Odd L ⇒ the exact middle either way.
- Same-wave ordering (Q12): a special created in a wave survives everything in that wave (including a detonation covering its cell) and does not detonate in that wave. A charged stone that is part of the creating match still detonates; the new special occupies the placement cell afterwards.

#### Detonation
- A charged stone that is cleared (by a match, a blast, or an unlock) detonates in the same wave: its blast destroys every occupied cell of the 3×3 around it (clipped to the board, incl. its own cell) not already cleared this wave. Charged stones destroyed by a blast detonate in turn, same wave. Master keys inside a blast are destroyed without effect.

#### Master key activation (always legal moves)
- A swap where either cell holds a master key is always legal. A board with >= 1 master key therefore always has a legal move (a key always has an occupied neighbour on a full board); `legal_moves`/`find_legal_move` include every key swap in their existing scan order.
- Key ⇔ colored stone (plain or charged): the two stones exchange cells; the key is consumed; every stone of the other stone's color is cleared (charged ones detonate). This is wave c = 1; no run matching is evaluated in it; gravity, spawn, cascades (c = 2, 3, ...) follow as usual.
- Key ⇔ key (Q4): every master key on the board is destroyed; no color cleared. Wave c = 1, then gravity/spawn/cascades.

#### Scoring (per wave, chain index c)
- Match group (Q1): `match × c` (10 × c). Flat bonus, not × c, at most one per group: `len5` (+20) if a run >= 5; else `len4` (+10) if a run of exactly 4; else `cross` (+10) if >= 2 runs (Q9); else 0. No other creation bonus (Q19).
- Key ⇔ colored: `key_use` (75) + `key_plain` (20) per plain stone + `key_charged` (60) per charged stone cleared by the unlock (the consumed key itself scores nothing).
- Key ⇔ key: `key_use` (75) flat; nothing per key.
- Detonation (Q6): `blast_plain` (20) per plain + `blast_charged` (60) per charged stone destroyed by a blast. A stone scores once; stones of the triggering match (or unlock) score through it only.
- Master key destroyed by a blast: `keylost` (0) (Q7).
- `raw` = sum for the wave. Job multiplier (Q2) = 1 + 0.5·(job − 1), job starts at 1; `multiplier_x2(job) = job + 1`. `gain = raw × (job + 1) / 2`, integer, floored per wave (Q20). `take += gain; haul += gain`.
- Worked examples (ids E1–E7; each one unit test):
  - E1 job 1, c = 1, run of 3 → raw 10, gain 10.
  - E2 job 1, c = 1, run of 4 → 20.
  - E3 job 1, c = 1, run of 5 → 30.
  - E4 job 1, c = 2, L of 3+3 → 30.
  - E5 job 1, c = 1, run of 3 containing a charged stone whose blast destroys 6 other plain stones → 10 + 120 = 130.
  - E6 job 1, key swap clearing 9 plain stones and 1 charged stone whose blast destroys 8 other plain stones → 75 + 180 + 60 + 160 = 475.
  - E7 job 2, key swap clearing 6 plain stones → raw 195, gain 292.

#### Jobs
- Haul target (Q3) = `(50 + 15n)(10 + 5n)`, n = job − 1: jobs 1–4 → 500, 975, 1600, 2375.
- After a move fully resolves (Q16): haul >= target ⇒ phase `jobComplete`, tail step `jobComplete`, the outgoing board is NOT checked for game over. Otherwise no legal move ⇒ phase `gameOver`, tail step `gameOver`.
- Next job (Q5): explicit call, valid only in `jobComplete`: job + 1, haul = 0 (overflow above target discarded here), fresh board from `generate_board` with the game's rng (never game over: it has a legal move), phase `playing`. Leftover specials dropped unscored.
- Errors that change nothing: `swap` or tip-off in a phase other than `playing`; next job outside `jobComplete`.
- Tip-off (paid, Q10): returns one legal swap; cost = `tip` × multiplier = 25 × (job + 1) (`tip × (job+1) / 2`); subtracted from take and from haul, each floored at 0. Job 3 costs 100.
- Free hint peek (for idle tip-off): returns one legal swap, no cost, no state change.

#### Stats per game (Q8)
- take, jobs completed, stones taken (every destroyed stone, specials included), longest chain, charged stones made, master keys made, plus a time-played field the shell sets (engine never changes it).

### Script contract (exact; selfplay and replay rely on it)
- New/changed `Step` variants (same serde tag `kind`, camelCase):
  - `clear { cause, cells }` — `cause` ∈ `match | blast | unlock | keys`; JSON `{"kind":"clear","cause":"match","cells":[...]}`. Emitted once per match group, once per detonation (possibly with empty `cells`), once per unlock, once per key⇔key.
  - `detonate { cell }` — marker; board unchanged on replay.
  - `unlock { cell, color }` — marker; `cell` = the key's cell after the exchange (the colored stone's original cell), `color` = color being cleared; board unchanged on replay.
  - `create { cell, special }` — `special` serializes exactly like the stone placed (`{"color":"ruby","kind":"charged"}` or `{"kind":"masterKey"}`); replay places that stone; cell must be empty on replay (new `ReplayError` variant otherwise).
  - `score { raw, gain, take, haul, chain }` — u64 except `chain: u32`; `take`/`haul` are the totals after this wave; replay no-op.
  - `jobComplete` — tail step; replay no-op. `gameOver` unchanged.
- Every cell destroyed in a wave appears in exactly one `clear` of that wave (replay rejects clearing an empty cell).
- Match wave step order: (1) `clear{match}` per group in `match_groups` order; (2) detonation queue, FIFO, seeded with the charged stones cleared in (1) in step order then `Cell` order — per entry `detonate{cell}` then `clear{blast, cells}` (cells row-major), enqueueing charged stones it destroyed; (3) `create` per special-creating group in group order; (4) `fall`; (5) `spawn`; (6) `score` — always the last step of every wave.
- Unlock wave (c = 1): `unlock{cell,color}`, `clear{unlock, cells}` (key cell + every stone of `color`, row-major), detonation queue as above, `fall`, `spawn`, `score`.
- Key⇔key wave (c = 1): `clear{keys, cells}` (every key cell, row-major), `fall`, `spawn`, `score`.
- `lead` = `[swap{a,b}]` for every legal move including key swaps; `[swap, revert]` for an illegal one. `tail` = `[jobComplete]`, `[gameOver]`, or empty.
- Stones taken for a move = total cells across all its `clear` steps.

### Snapshot contract
- `Snapshot` (camelCase) gains `job`, `take`, `haul`, `haulTarget`, `stats`; `Phase` gains `jobComplete` (JSON `"jobComplete"`).
- Stone JSON: plain `{"color":"ruby","kind":"plain"}` (unchanged), charged `{"color":"ruby","kind":"charged"}`, master key `{"kind":"masterKey"}`.

### selfplay contract (`src-core/examples/selfplay.rs`)
- Grammar: `--seeds N --moves M [--specials]` | `--seed S --moves M --digest` | `--tuning` (alone, no `--moves`). Anything else → usage on stderr, exit 2.
- Always full rules, every invariant always checked. On `jobComplete` both modes call next job (deterministically). Policy without `--specials`: uniform random legal move from the picker, as in M1.
- Invariants per move (in addition to M1's, adapted): every wave's last step is its single `score`; `score.chain == wave.chain`; `gain == raw × (job+1) / 2`; take/haul are running sums of gains starting from the pre-move values; snapshot take/haul equal the last score's; phase transitions valid (`playing` → `playing|jobComplete|gameOver` by swap; `jobComplete` → `playing` only by next job; `gameOver` terminal); after a swap `jobComplete ⇔ haul >= target`, and `gameOver ⇔ haul < target && no legal move`; tail matches phase; next job gives haul 0, job + 1, full board without runs, a legal move.
- Output without `--specials`: exactly `selfplay ok seeds=N`.
- `--specials`: policy sometimes (decided by the picker rng) prefers master-key swaps and swaps that would create or clear (detonate) a special; across all seeds requires >= 1 charged `create`, >= 1 `detonate`, >= 1 master-key `create`, >= 1 key activation (`unlock` or `clear{keys}`), else violation exit 1. Output exactly `selfplay ok seeds=N specials=yes`.
- `--tuning`: prints exactly one line from `Tuning::default()` and the multiplier/target functions for jobs 1–4, exit 0:
  `tuning match=10 len4=10 len5=20 cross=10 key=75/20/60 blast=20/60 keylost=0 tip=50 mult_x2=2,3,4,5 targets=500,975,1600,2375`
- `--digest`: unchanged format (16 hex digits); value may differ from M1.

### Rule test registry
"One worked-example unit test per rule": each test builds a concrete board/state and asserts exact outcomes (cells, steps, numbers). Test fn names start with the id: `rule_rNN_<snake_desc>` / `example_eN_<snake_desc>` (the trailing `_` is required by the DoD grep). A test may carry only one id; one id may have several tests.

| id | rule |
| --- | --- |
| R01 | charged created by a run of exactly 4 |
| R02 | charged created by L/T/+ (two same-color runs sharing a cell) |
| R03 | detonation: 3×3 incl. itself, clipped at edges, chained charged detonate same wave, key inside destroyed without effect |
| R04 | master key created by run 5+, precedence over charged incl. 5+ crossing a run |
| R05 | master key never part of a run; any key swap legal; key on board ⇒ legal move exists |
| R06 | key ⇔ colored: exchange, key consumed, color cleared, charged of color detonate, no matching in wave 1, cascades follow |
| R07 | key ⇔ key: all keys destroyed, no color cleared |
| R08 | placement, player's wave (b, else a) |
| R09 | placement, cascade (intersection; middle; even-length row = left, column = lower) |
| R10 | same-wave ordering: created special survives, does not detonate; creating charged still detonates |
| R11 | match-group score 10×c + one flat bonus (len5 / len4 / cross) |
| R12 | key-use score (colored and key⇔key) |
| R13 | detonation score; a stone scores once |
| R14 | key destroyed by blast scores keylost (0) |
| R15 | multiplier and floored gain; take and haul += gain |
| R16 | haul target function jobs 1–4 |
| R17 | job completion: phase, tail step, no game-over check on that board |
| R18 | game over when haul < target and no legal move |
| R19 | next job: job+1, haul 0, fresh board, playing, specials dropped |
| R20 | phase errors: swap/tip-off outside playing, next job outside jobComplete; state unchanged |
| R21 | tip-off cost 25×(job+1), floored at 0 on take and haul (job 3 = 100) |
| R22 | free hint peek: legal swap, no cost, no change |
| R23 | stats: take, jobs completed, stones taken, longest chain, charged made, keys made, time-played settable |
| R24 | script contract: clear causes, step order, one score per wave closing it, replay reproduces board |
| R25 | snapshot fields: job, take, haul, haulTarget, stats, phase jobComplete JSON |

## Constraints
- Scope: `src-core/` only. Read the existing code and extend it; keep module structure; new modules allowed.
- No Tauri, I/O, clock, or global state in the library; `#![forbid(unsafe_code)]` stays; no panics on reachable input (no `unwrap`/`expect`/indexing that can fail outside tests; use checked/saturating arithmetic on all score/target math).
- Determinism: identical seed + identical calls ⇒ identical scripts and states, also across processes. No `HashMap`/`HashSet` in `src-core` (use `Vec`, `BTreeMap`, `BTreeSet`, or `[[_; 8]; 8]`). All randomness from the game's `GameRng`; specials logic consumes no rng.
- `GameState` stays `Clone + PartialEq + Serialize + Deserialize`; serde round trip of a mid-game state continues identically (selfplay checks this every move). `GameState::new(seed)` keeps its signature and uses `Tuning::default()`.
- Tuning: one `pub struct Tuning` (re-exported at crate root, `Default`) holds every number: match 10, len4 10, len5 20, cross 10, key_use 75, key_plain 20, key_charged 60, blast_plain 20, blast_charged 60, keylost 0, tip 50, target coefficients 50/15/10/5, multiplier base/step. Methods (or free fns taking `&Tuning`) `multiplier_x2(job) -> u64` and `haul_target(job) -> u64` are the single source for multiplier and target; tip-off cost and gain use them.
- Each Q-marked behaviour (Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q16, Q19, Q20) lives behind one `Tuning` field or one function, so a later change touches one place plus its tests.
- Script, snapshot, stone, and selfplay contracts in Context are exact (JSON shapes, step order, output strings).
- Every rule R01–R25 and example E1–E7 has a unit test named per the Rule test registry.
- Formatting: `cargo fmt` with max_width 132 (see Commands). clippy `-D warnings` on all targets incl. tests and the example.
- Performance: the selfplay DoD commands run in debug builds; keep each under ~5 minutes. The `--specials` preference check must be cheap (local inspection of the swapped cells' lines/neighbourhood, or a bounded number of simulations), not a full simulation of every legal move every turn.

## Assumptions
- Haul is not clamped at job completion; the snapshot in `jobComplete` shows the full haul; next job resets it to 0 (that reset is the "overflow discarded").
- Stones taken counts every cell in every `clear` step (the consumed key of an unlock and keys destroyed by key⇔key or blasts included).
- Jobs completed increments when the phase becomes `jobComplete`. Charged/keys made count `create` steps by kind. Longest chain = max number of waves of one move.
- Tip-off and hint both return the first move of `legal_moves` order (`find_legal_move`). Tip-off returns the swap and the cost actually charged; with no legal move while playing (unreachable) it returns an error, never panics. Hint returns `Option`, never errors.
- Moves counter (if kept) counts legal swaps only; next job and tip-off are not moves.
- Time played: a `u64` milliseconds field in stats (e.g. `time_played_ms`, JSON `timePlayedMs`) with a `GameState` setter; default 0.
- `Counters` may be replaced by or folded into `Stats`; `Snapshot` exposes `stats`.
- Error types for tip-off / next job are new or shared enums with Display + Error; `SwapError` stays for `swap`.

## Out of scope
- Persistence files, Tauri shell commands, UI/frontend, narration, `src-tauri/` changes, CI changes, a repo rustfmt.toml.

## Definition of Done (project)
```dod
# rust format
cmd: cargo fmt --all --check
expect: exit 0
# core clippy
cmd: cargo clippy -p jewel-thief-core --all-targets -- -D warnings
expect: exit 0
# core tests
cmd: cargo test -p jewel-thief-core
expect: exit 0
# selfplay invariants
cmd: cargo run -q -p jewel-thief-core --example selfplay -- --seeds 200 --moves 300
expect: selfplay ok seeds=200
# selfplay specials
cmd: cargo run -q -p jewel-thief-core --example selfplay -- --seeds 200 --moves 2000 --specials
expect: selfplay ok seeds=200 specials=yes
# rule numbers
cmd: cargo run -q -p jewel-thief-core --example selfplay -- --tuning
expect: tuning match=10 len4=10 len5=20 cross=10 key=75/20/60 blast=20/60 keylost=0 tip=50 mult_x2=2,3,4,5 targets=500,975,1600,2375
# determinism
cmd: a=$(cargo run -q -p jewel-thief-core --example selfplay -- --seed 7 --moves 2000 --digest); b=$(cargo run -q -p jewel-thief-core --example selfplay -- --seed 7 --moves 2000 --digest); [ -n "$a" ] && [ "$a" = "$b" ] && echo same
expect: same
# rule tests R01-R25 present
cmd: cargo test -q -p jewel-thief-core -- --list 2>/dev/null | grep -oE 'rule_r(0[1-9]|1[0-9]|2[0-5])_' | sort -u | wc -l
expect: 25
# worked examples E1-E7 present
cmd: cargo test -q -p jewel-thief-core -- --list 2>/dev/null | grep -oE 'example_e[1-7]_' | sort -u | wc -l
expect: 7
# no hash collections
cmd: grep -rlE 'Hash(Map|Set)' src-core | wc -l
expect: 0
```
