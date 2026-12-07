# jewel-thief-m1 — Brief

## Goal
Build `jewel-thief-core`: a deterministic, fully tested rules engine for plain stones on an 8×8 match-3 board — generation, swap validation, match/clear/fall/spawn cascade resolution emitting an animatable move script, legal-move search, game-over detection, and serde JSON round-trip of full state including the RNG — plus a `selfplay` example that checks invariants and prints a determinism digest.

## Context
- Project: Jewel Thief, noir match-3 desktop game (Tauri 2). Repo root `/home/john/projects/jewel-thief`. Cargo workspace (`Cargo.toml` at root, `resolver = "3"`, members `src-core`, `src-tauri`).
- `src-core/` = crate `jewel-thief-core` (edition 2024, version 0.0.1). Facts at commit d5066ed7d538e99693c9717309f63be37d1c6775:
  - `src-core/Cargo.toml`: `[package]` only, NO dependencies.
  - `src-core/src/lib.rs`: crate doc comment, `pub fn greeting(name: &str) -> String`, and a `#[cfg(test)] mod tests` with 2 tests. `greeting` is used by `src-tauri` — keep it and its tests unchanged (removed in Milestone 3).
  - No other files in `src-core/`. No `src-core/examples/`.
- `src-tauri/` = thin Tauri shell. NOT touched in this milestone.
- Rust toolchain: cargo 1.100.0 stable. Formatting config: `/home/john/projects/rustfmt.toml` (outside repo, parent dir) sets `max_width=132`; `cargo fmt` picks it up automatically. Do not add a rustfmt.toml to the repo.
- Baseline at d5066ed: `cargo fmt --all --check` exit 0; `cargo clippy -p jewel-thief-core --all-targets -- -D warnings` exit 0.
- Commands (run from repo root):
  - build: `cargo build -p jewel-thief-core --all-targets`
  - test: `cargo test -p jewel-thief-core`
  - lint: `cargo clippy -p jewel-thief-core --all-targets -- -D warnings`
  - format: `cargo fmt --all` (apply) / `cargo fmt --all --check` (verify) — Rust sources only
  - selfplay: `cargo run -q -p jewel-thief-core --example selfplay -- --seeds 200 --moves 300`
  - digest: `cargo run -q -p jewel-thief-core --example selfplay -- --seed 7 --moves 300 --digest`
- Dependencies to add (exactly these; crates are in the local cargo cache — if the network is unavailable, append `--offline` to cargo commands):
  - `src-core/Cargo.toml` `[dependencies]`: `rand_chacha = { version = "0.9", features = ["serde"] }`, `serde = { version = "1", features = ["derive"] }`
  - `[dev-dependencies]`: `serde_json = "1"`
  - `rand_chacha` 0.9 re-exports `rand_core` 0.9: use `rand_chacha::rand_core::{SeedableRng, RngCore}`; `ChaCha8Rng::seed_from_u64(u64)`, `RngCore::next_u32()`. `ChaCha8Rng` implements `Clone, PartialEq, Eq, Debug`, and `Serialize/Deserialize` with feature `serde`.
  - Adding deps rewrites root `Cargo.lock`; it is in scope.

### Game rules (plain stones)
- Grid: 8 columns × 8 rows. Cell addressed `{col,row}`, `col` 0..=7 left→right, `row` 0..=7, row 0 at TOP. Gravity pulls toward row 7.
- 7 colors, in this declaration order: ruby, sapphire, emerald, topaz, amethyst, aquamarine, diamond.
- Run: ≥3 consecutive same-color stones in one row or one column.
- Match group: union of runs of the same color that share ≥1 cell (transitively). Same-color runs that do not share a cell are separate groups. One `clear` step per match group.
- Legal swap: two orthogonally adjacent in-bounds cells, and swapping their stones creates ≥1 run (at either cell). Same-color swaps never create a new run unless one already existed — at rest no runs exist, so they are illegal.
- Swap request handling, checked in this order:
  1. phase ≠ `playing` → error `NotPlaying`, state unchanged.
  2. either cell out of bounds → error `OutOfBounds`, state unchanged.
  3. cells not orthogonally adjacent (incl. identical cells, diagonals) → error `NotAdjacent`, state unchanged.
  4. adjacent but creates no run → Ok script `[swap, revert]`, board and counters unchanged, RNG untouched.
  5. legal → resolve (below).
- Resolution loop, wave chain index `c` starts at 1 (the player's wave), +1 per cascade wave:
  1. find all match groups on the board; if none, stop.
  2. for each group (deterministic order, see API): call the resolution hook, emit `clear{cells}`; remove all group cells simultaneously.
  3. gravity: in each column, remaining stones fall straight down preserving order; emit one `fall{moves}` step (may be empty).
  4. spawn: fill every empty cell with a new random plain stone; emit one `spawn{cells, colors}` step.
  5. `c += 1`, repeat.
  Record the longest chain reached (max `c` with ≥1 group) in counters.
- After a legal move resolves: if no legal swap exists, phase becomes `gameOver` and a `gameOver` step is emitted at the end of the script.
- Generation: board has no runs AND ≥1 legal swap. A fresh game is therefore never game over.
- Determinism: same seed + same sequence of swap inputs ⇒ byte-identical states, scripts, and JSON. All randomness comes from the one serializable RNG inside the game state; nothing reads clock, environment, files, or OS entropy.

### Public API contract (all in `jewel-thief-core`; names are binding so parallel work agrees)
Module layout under `src-core/src/` (each `pub mod` declared in `lib.rs`; `lib.rs` also `pub use`s the main types at crate root):
- `rng.rs`
  - `pub struct GameRng(ChaCha8Rng)` — derives `Clone, Debug, PartialEq, Eq, Serialize, Deserialize` (serde transparent).
  - `GameRng::from_seed(seed: u64) -> GameRng` = `ChaCha8Rng::seed_from_u64(seed)`.
  - `GameRng::next_color(&mut self) -> Color` = `Color::ALL[(next_u32() % 7) as usize]`. Every random stone in generation and spawn is drawn by exactly this method.
- `board.rs`
  - `pub const COLS: usize = 8; pub const ROWS: usize = 8;`
  - `pub enum Color { Ruby, Sapphire, Emerald, Topaz, Amethyst, Aquamarine, Diamond }` + `pub const ALL: [Color; 7]` in that order; serde `rename_all = "camelCase"`. Derive `Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize`.
  - `pub enum StoneKind { Plain }` — extension point; Milestone 2 adds special kinds. serde camelCase.
  - `pub struct Stone { pub color: Color, pub kind: StoneKind }`; `Stone::plain(color)`.
  - `pub struct Cell { pub col: u8, pub row: u8 }` — serde JSON `{"col":c,"row":r}`. Fields declared `col` then `row` (JSON key order). Derive `Clone, Copy, Debug, PartialEq, Eq, Hash` + serde; implement `Ord`/`PartialOrd` MANUALLY comparing `(row, col)` (row-major order; a derive would compare col first). `Cell::new(col, row)`, `Cell::in_bounds(&self) -> bool`, `Cell::is_adjacent(&self, other) -> bool`.
  - `pub struct Board { rows: [[Option<Stone>; COLS]; ROWS] }` indexed `[row][col]`; serde JSON `{"rows":[[stone|null,…8],…8]}`. Methods: `get(&self, Cell) -> Option<Stone>` (None for out-of-bounds or empty), `set(&mut self, Cell, Option<Stone>)` (no-op out of bounds), `swap(&mut self, a, b)`, `is_full(&self) -> bool`, `from_colors(colors: [[Color; COLS]; ROWS]) -> Board` (indexed `[row][col]`, all plain — used by tests to craft boards).
- `matching.rs`
  - `pub struct MatchGroup { pub color: Color, pub cells: Vec<Cell> }` — `cells` sorted ascending by `(row, col)`, no duplicates.
  - `pub fn find_runs(board: &Board) -> Vec<Vec<Cell>>`; `pub fn match_groups(board: &Board) -> Vec<MatchGroup>` — groups ordered by their first (smallest) cell; `pub fn has_runs(board: &Board) -> bool`.
- `moves.rs`
  - `pub fn is_legal_swap(board: &Board, a: Cell, b: Cell) -> bool`.
  - `pub fn legal_moves(board: &Board) -> Vec<(Cell, Cell)>` — scan cells row 0..8, col 0..8; for each try right neighbour then down neighbour; pair is `(cell, neighbour)`.
  - `pub fn find_legal_move(board: &Board) -> Option<(Cell, Cell)>` = first element of that scan order (must not allocate the full list).
- `generate.rs`
  - `pub fn generate_board(rng: &mut GameRng) -> Board`: fill cells row-major (row 0..8, col 0..8); for each cell draw `next_color()` repeatedly until the stone does not complete a run with the two cells to its left or the two above; when the board is full, if `find_legal_move` is None, discard and refill from scratch with the same RNG stream. Loop until valid (terminates with probability 1; no explicit cap, no panic).
- `script.rs`
  - `pub struct FallMove { pub from: Cell, pub to: Cell }`.
  - `pub enum Step { Swap { a: Cell, b: Cell }, Revert { a: Cell, b: Cell }, Clear { cells: Vec<Cell> }, Fall { moves: Vec<FallMove> }, Spawn { cells: Vec<Cell>, colors: Vec<Color> }, GameOver }` — serde `tag = "kind"`, `rename_all = "camelCase"`. Extension point: Milestone 2 adds step kinds.
  - `pub struct Wave { pub chain: u32, pub steps: Vec<Step> }`.
  - `pub struct MoveScript { pub lead: Vec<Step>, pub waves: Vec<Wave>, pub tail: Vec<Step>, pub snapshot: Snapshot }` — `lead` = `[Swap]` (legal) or `[Swap, Revert]` (illegal adjacent); `waves` = one per resolution wave, chain 1,2,3…, each `[Clear…(one per group), Fall, Spawn]`; `tail` = `[GameOver]` or `[]`. Illegal adjacent: `waves` and `tail` empty.
  - Fall order: columns ascending; within a column, stones processed bottom→top; only stones whose row changes are listed. Spawn order: columns ascending, within a column rows ascending (top→down); `cells[i]` receives `colors[i]`; colors are drawn from the RNG in exactly this order.
  - `pub fn replay(before: &Board, script: &MoveScript) -> Result<Board, ReplayError>` — applies `lead`, each wave's steps, `tail` to a copy: Swap swaps, Revert swaps back, Clear empties cells, Fall moves stone from→to (to must be empty), Spawn places plain stones, GameOver no-op. Any inconsistency (clear of empty cell, fall onto occupied cell, spawn onto occupied cell, `cells.len() != colors.len()`) → `Err`, never panic.
- `game.rs`
  - `pub enum Phase { Playing, GameOver }` — serde camelCase (`"playing"`, `"gameOver"`). Extension point: Milestone 2 adds `JobComplete`.
  - `pub struct Counters { pub moves: u32, pub longest_chain: u32, pub stones_cleared: u32 }` — `moves` = legal swaps made; saturating arithmetic. serde camelCase.
  - `pub struct Snapshot { pub board: Board, pub phase: Phase, pub seed: u64, pub counters: Counters }`.
  - `pub struct GameState { board: Board, rng: GameRng, seed: u64, phase: Phase, counters: Counters }` — derives `Clone, Debug, PartialEq, Eq, Serialize, Deserialize`. Getters for each field.
  - `GameState::new(seed: u64) -> GameState` (board from `generate_board(&mut GameRng::from_seed(seed))`, phase Playing, counters zero).
  - `GameState::swap(&mut self, a: Cell, b: Cell) -> Result<MoveScript, SwapError>`; `pub enum SwapError { NotPlaying, OutOfBounds, NotAdjacent }` (implements `Display` + `std::error::Error`).
  - `GameState::find_legal_move(&self) -> Option<(Cell, Cell)>`, `GameState::snapshot(&self) -> Snapshot`.
- `resolve.rs`
  - `pub trait ResolveHooks { fn on_group(&mut self, chain: u32, group: &MatchGroup) {} }` — default no-op. Called once per match group, before its `clear` step is emitted. Extension point: Milestone 2 uses it for special creation/effects and per-group scoring. `pub struct NoHooks;` implements it.
  - `pub fn resolve(board: &mut Board, rng: &mut GameRng, hooks: &mut impl ResolveHooks) -> Vec<Wave>` — the loop in "Game rules"; `GameState::swap` calls it and derives `longest_chain` (= number of waves) and `stones_cleared` from the waves.

### selfplay example (`src-core/examples/selfplay.rs`)
- Args parsed from `std::env::args` by hand (no new deps). Two modes:
  - `--seeds N --moves M`: for each seed in `0..N`: `GameState::new(seed)`; up to M moves, stop early at `gameOver`. Each move: pick uniformly among `legal_moves(board)` using a separate move-picker `ChaCha8Rng::seed_from_u64(seed ^ 0x9E37_79B9_7F4A_7C15)` (index = `next_u32() % len`) — never the game's RNG. After each move check, in order:
    1. board full (`is_full`);
    2. no runs at rest (`!has_runs`);
    3. `replay(board_before, &script)` == `script.snapshot.board` and `script.snapshot == state.snapshot()`;
    4. serde round-trip: `serde_json::from_str::<GameState>(&serde_json::to_string(&state))` equals `state`; if phase is playing, apply the same next move to both original and clone and require equal scripts and equal states (then continue with the original);
    5. `phase == GameOver` iff `find_legal_move` is None.
  - On success print exactly one stdout line `selfplay ok seeds=N`, exit 0. On first violation print `selfplay violation seed=<s> move=<k>: <what>` to stderr, exit 1.
  - `--seed S --moves M --digest`: same game + move-picker for seed S, up to M moves (stop at gameOver), then print exactly one stdout line: FNV-1a 64-bit hash (offset 0xcbf29ce484222325, prime 0x100000001b3, implemented inline) of the bytes of `serde_json::to_string(&state)`, formatted `{:016x}`. Exit 0.
  - Bad/missing args: usage on stderr, exit 2.

## Constraints
- Scope: `src-core/**` and root `Cargo.lock` only. Never modify `src-tauri/`, root `Cargo.toml`, CI, frontend files.
- `jewel-thief-core` must not depend on Tauri or do I/O, clock, env, threads, or OS randomness in `src-core/src/` (the example may read args and print).
- `#![forbid(unsafe_code)]` at the top of `src-core/src/lib.rs`.
- No panics on reachable input from the public API: no `unwrap`/`expect`/unchecked indexing on values derived from caller input in library code (tests and the example may unwrap). Out-of-bounds cells yield errors/None, not panics.
- Rust 2024; `cargo fmt --all --check` and `cargo clippy -p jewel-thief-core --all-targets -- -D warnings` must pass (examples and tests included). Max line width 132 (from parent rustfmt.toml).
- Determinism: no `HashMap`/`HashSet` iteration influencing output order; std `DefaultHasher` not used for the digest.
- Extension points required (enum variants/trait as listed in the API contract): `StoneKind`, `Step`, `Phase`, `ResolveHooks`.
- Unit tests (`#[cfg(test)] mod tests` per module) cover at least: run detection horizontal/vertical/length 4–5; L/T-shaped same-color overlap → one group; same-color non-overlapping runs → two groups; legal/illegal swap detection incl. edges/corners; `find_legal_move` None on a crafted no-move board; generation for several seeds has no runs, ≥1 legal move, full board; swap errors (NotPlaying, OutOfBounds, NotAdjacent) leave state unchanged; illegal adjacent swap → `[Swap, Revert]`, board unchanged; legal swap → waves chain 1.., board full, no runs; replay reproduces snapshot; serde JSON round-trip of `GameState` continues identically; same seed ⇒ same board, different seeds ⇒ different boards.

## Assumptions
- `rand_chacha` 0.9's `ChaCha8Rng` serde format and stream are stable for the pinned `Cargo.lock`; cross-version digest stability is not required.
- `next_u32() % 7` modulo bias (~1e-9) is acceptable.
- Random selfplay at 200 seeds × 300 moves runs in reasonable time in a debug build (cheap 8×8 scans).
- Game over may occur in random play; seeds stop there.

## Out of scope
Special stones, scoring, haul/jobs, tip-off/hints, persistence files, Tauri commands/shell, UI, removing `greeting`, CI changes.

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
# determinism
cmd: a=$(cargo run -q -p jewel-thief-core --example selfplay -- --seed 7 --moves 300 --digest); b=$(cargo run -q -p jewel-thief-core --example selfplay -- --seed 7 --moves 300 --digest); [ -n "$a" ] && [ "$a" = "$b" ] && echo same
expect: same
# seed sensitivity
cmd: a=$(cargo run -q -p jewel-thief-core --example selfplay -- --seed 7 --moves 300 --digest); b=$(cargo run -q -p jewel-thief-core --example selfplay -- --seed 8 --moves 300 --digest); [ "$a" != "$b" ] && echo differ
expect: differ
# digest format
cmd: cargo run -q -p jewel-thief-core --example selfplay -- --seed 7 --moves 300 --digest | grep -cE '^[0-9a-f]{16}$'
expect: 1
# forbid unsafe
cmd: grep -c '^#!\[forbid(unsafe_code)\]' src-core/src/lib.rs
expect: 1
# no tauri dependency in core
cmd: cargo tree -p jewel-thief-core -e normal --prefix none | grep -ci tauri || true
expect: 0
# shell untouched
cmd: git diff --name-only d5066ed7d538e99693c9717309f63be37d1c6775 -- src-tauri Cargo.toml | wc -l
expect: 0
# extension points
manual: StoneKind, Step, Phase enums and ResolveHooks trait exist as in the brief's API contract and are the obvious places for Milestone 2 specials/scoring/jobComplete.
```
