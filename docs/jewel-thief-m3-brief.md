# jewel-thief-m3 — Brief

## Goal
Expose the Jewel Thief rules core (`jewel-thief-core`) to the web UI through Tauri 2 commands with a typed camelCase JSON protocol pinned by shared golden fixtures in `protocol/fixtures/`, persist save / high scores / settings in the app data dir, and remove the template "greet" sample everywhere. The frontend stays a placeholder until Milestone 4; only `src/api.ts` (typed wrappers) and its tests are built here.

## Context

### Repository
- Root: `/home/john/projects/jewel-thief`. Cargo workspace (`Cargo.toml`, resolver 3, members `src-core`, `src-tauri`), edition 2024. pnpm 12 frontend (Vite 8, Vitest 5, TypeScript 6.0.3, ESLint 10 flat config, Prettier 3).
- Layers: `src-core` (crate `jewel-thief-core`, all rules, NO Tauri) → `src-tauri` (package `jewel-thief`, thin shell, no rules) → `src/api.ts` (the ONLY frontend module importing `@tauri-apps/api`).
- Facts below were read at commit `4c0aef9`; line numbers shift with edits — re-verify against live source.

### Commands (run from repo root)
| purpose | command |
| --- | --- |
| install JS deps (fresh worktree has no `node_modules/`) | `pnpm install --frozen-lockfile` |
| build frontend → `dist/` (REQUIRED before any cargo command that compiles `src-tauri`: `tauri::generate_context!` embeds `../dist`) | `pnpm build` |
| rust format (apply) | `cargo fmt --all -- --config max_width=132` |
| rust format (check) | `cargo fmt --all --check -- --config max_width=132` |
| clippy | `pnpm build >/dev/null && cargo clippy --workspace --all-targets -- -D warnings` |
| rust tests (all) | `pnpm build >/dev/null && cargo test --workspace` |
| shell crate tests only | `pnpm build >/dev/null && cargo test -p jewel-thief` |
| list shell lib tests | `cargo test -p jewel-thief --lib -- --list` |
| frontend tests | `pnpm test` (vitest run; `include: ['src/**/*.test.ts']`, environment jsdom) |
| lint / types | `pnpm lint && pnpm typecheck` |
| prettier (check / apply to one path) | `pnpm format:check` / `pnpm exec prettier --write <path>` |

- rustfmt: the effective config is `/home/john/projects/rustfmt.toml` (`max_width=132`), a PARENT-directory file; the repo has none. A checkout outside `/home/john/projects` falls back to width 100 and plain `cargo fmt` would reformat untouched files. Always pass `-- --config max_width=132` as in the table. Never reformat files outside your scope.
- `.prettierrc.json`: `semi: true, singleQuote: true, trailingComma: "all", printWidth: 132, endOfLine: "auto"`.
- `.prettierignore` currently ends with `docs/jewel-thief-*.md` and `docs/PLAN.md`. `pnpm format:check` currently FAILS on `docs/branding/preview.html`, `docs/branding/tokens.css`, `docs/branding/tokens.json` and 9 files under `docs/sources/`. Fix: append lines `docs/branding/` and `docs/sources/` to `.prettierignore`. Never edit files in those dirs.
- `tsconfig.json`: `include: ["src"]`, `types: []`, `moduleResolution: "bundler"`, strict, `noUnusedLocals`, `noUnusedParameters`. Verified: a static JSON import (`import x from '../protocol/fixtures/x.json'`) typechecks under this config unchanged (TS 6 default `resolveJsonModule`) and Vite/Vitest load JSON natively. No `@types/node` is installed: do NOT use `node:fs` in tests.
- Workspace has no new-dependency budget: everything here is doable with std, `serde`, `serde_json`, `tauri` 2, `jewel-thief-core` (all already in `src-tauri/Cargo.toml`) and `@tauri-apps/api` (`invoke` from `@tauri-apps/api/core`, `mockIPC`/`clearMocks` from `@tauri-apps/api/mocks`).

### Core public API (`src-core`, re-exported from `src-core/src/lib.rs`)
`pub use board::{Board, COLS, Cell, Color, ROWS, Stone, StoneKind}; game::{ActionError, GameState, Phase, Snapshot, Stats, SwapError, TipOff}; script::{ClearCause, FallMove, MoveScript, ReplayError, Step, Wave}; tuning::Tuning; rng::GameRng;` (+ modules `matching`, `moves`, `resolve`, `generate`, `specials`).

`GameState` (all fields private; derives `Clone, Debug, PartialEq, Eq, Serialize, Deserialize`; serde field names `board, rng, seed, phase, job, haul, stats`, no rename):
- `GameState::new(seed: u64) -> GameState` — job 1, phase playing, generated board with ≥1 legal move.
- `GameState::with_board(seed: u64, board: Board, job: u32) -> GameState` — `#[doc(hidden)]` test constructor, phase playing.
- `swap(&mut self, a: Cell, b: Cell) -> Result<MoveScript, SwapError>` — errors `NotPlaying` ("game is not in play"), `OutOfBounds` ("cell is out of bounds"), `NotAdjacent` ("cells are not adjacent"). An adjacent swap that makes no match returns `Ok` with `lead = [swap, revert]`, empty waves/tail, unchanged state. A resolving swap ends with phase `jobComplete` (haul ≥ target, tail `[jobComplete]`), `gameOver` (no legal move left, tail `[gameOver]`) or `playing`.
- `hint(&self) -> Option<(Cell, Cell)>` — free, no state change, does not check phase.
- `tip_off(&mut self) -> Result<TipOff, ActionError>` — paid; errors `NotPlaying` ("game is not in play"), `NoLegalMove` ("no legal move available"). Deducts cost from take and haul. Never changes phase.
- `next_job(&mut self) -> Result<Snapshot, ActionError>` — error `NotJobComplete` ("job is not complete"); job+1, haul 0, new board, phase playing.
- `snapshot(&self) -> Snapshot`; getters `phase() take() job() haul() haul_target() seed() stats()`; `set_time_played_ms(&mut self, ms: u64)` (there is no "add" — read `stats().time_played_ms`, add, set).
- Error enums implement `Display` with the quoted strings above.

Core serde wire shapes (already camelCase; the shell serializes these core types directly):
- `Cell` → `{"col": 0-7, "row": 0-7}`.
- `Color` → `"ruby" | "sapphire" | "emerald" | "topaz" | "amethyst" | "aquamarine" | "diamond"`.
- `Stone` → `{"color": Color, "kind": "plain"}` | `{"color": Color, "kind": "charged"}` | `{"kind": "masterKey"}` (no `color` key on master keys).
- `Board` → `{"rows": [[Stone | null; 8 cols]; 8 rows]}`, indexed `rows[row][col]`.
- `Phase` → `"playing" | "jobComplete" | "gameOver"`.
- `Stats` → `{"moves","take","jobsCompleted","stonesTaken","longestChain","chargedMade","keysMade","timePlayedMs"}` (all numbers).
- `Snapshot` → `{"board": Board, "phase": Phase, "seed", "job", "take", "haul", "haulTarget", "stats": Stats}`.
- `Step` (internally tagged by `kind`): `{"kind":"swap","a":Cell,"b":Cell}`, `{"kind":"revert","a":Cell,"b":Cell}`, `{"kind":"clear","cause":"match"|"blast"|"unlock"|"keys","cells":[Cell]}`, `{"kind":"detonate","cell":Cell}`, `{"kind":"unlock","cell":Cell,"color":Color}`, `{"kind":"create","cell":Cell,"special":Stone}`, `{"kind":"fall","moves":[{"from":Cell,"to":Cell}]}`, `{"kind":"spawn","cells":[Cell],"colors":[Color]}`, `{"kind":"score","raw","gain","take","haul","chain"}`, `{"kind":"jobComplete"}`, `{"kind":"gameOver"}` — 11 kinds.
- `Wave` → `{"chain": n, "steps": [Step]}`; `MoveScript` → `{"lead": [Step], "waves": [Wave], "tail": [Step], "snapshot": Snapshot}`.
- `TipOff` → `{"a": Cell, "b": Cell, "cost": n}`.

### Template sample to remove (all occurrences of `greet`, case-insensitive)
- `src-core/src/lib.rs`: `pub fn greeting` + doc comment + its `#[cfg(test)] mod tests` (2 tests).
- `src-tauri/src/main.rs`: `struct Greeting`, `fn greet`, `generate_handler![greet]`, test `greeting_serializes_to_the_wire_shape_the_frontend_expects`.
- `src/api.ts`: `Greeting`, `api.greet`; `src/api.test.ts`: greet tests.
- `src/main.ts`: greet form controller; `src/main.test.ts`: greet tests (whole file).
- `index.html`: `<form id="greet-form">…</form>` and `<p id="greet-output" …></p>` (keep `<main id="app"><h1>jewel-thief</h1></main>` and the `/src/main.ts` script tag).
- `src/styles.css`: rules `#greet-form`, `#greet-input`, `#greet-output`.

### Shell (target design)
`src-tauri` becomes lib + bin (Tauri 2 template layout):
- `src-tauri/Cargo.toml`: add `[lib]` with `name = "jewel_thief_lib"` (path default `src/lib.rs`; the `_lib` suffix avoids the lib/bin output-name collision).
- `src-tauri/src/main.rs`: keeps `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`; body only `fn main() { jewel_thief_lib::run() }`.
- `src-tauri/src/lib.rs`: `pub mod` declarations; `pub fn run()` building `tauri::Builder::default()` with `.setup(...)` (managed state), `.invoke_handler(tauri::generate_handler![...])` listing each command by its full path `commands::<name>` (no `use commands::*`), `.run(tauri::generate_context!())`; `pub const COMMANDS: &[(&str, &[&str])]` (command name, wire argument keys) placed directly beside the `generate_handler!` list, same order; a test `command_table_matches_commands_json` in lib.rs's `#[cfg(test)] mod tests`.
- Modules (all `pub`, so nothing is dead code in the lib):
  - `protocol` (`src-tauri/src/protocol.rs`): wire types below + `#[cfg(test)]` fixture tests.
  - `persist` (`src-tauri/src/persist.rs`): file I/O over a directory path, no Tauri types.
  - `clock` (`src-tauri/src/clock.rs`): `pub fn random_seed() -> u64`, `pub fn now_iso8601() -> String`, `pub fn iso8601_from_unix(secs: u64) -> String`.
  - `session` (`src-tauri/src/session.rs`): `Session` — all command behaviour, no Tauri types, dir path / seed / date injected.
  - `commands` (`src-tauri/src/commands.rs`): `#[tauri::command] pub fn` wrappers (must live in a module, not lib.rs root — Tauri's macro-generated items collide for `pub` commands at crate root).

Wire types (`protocol.rs`; each derives `Serialize, Deserialize, Clone, Debug, PartialEq, Eq` with `#[serde(rename_all = "camelCase")]`):
```rust
pub struct SwapResult { pub script: MoveScript, pub high_score_rank: Option<usize> }   // {"script":MoveScript,"highScoreRank":n|null}
pub struct TipOffResult { pub a: Cell, pub b: Cell, pub cost: u64, pub snapshot: Snapshot } // {"a","b","cost","snapshot"}
pub struct Hint { pub a: Cell, pub b: Cell }                                          // {"a","b"}
pub enum Motion { System, Reduced, Full }        // "system"|"reduced"|"full", Default = System
pub enum IdleTipOff { On, Off }                  // "on"|"off", Default = On
pub struct Settings { pub motion: Motion, pub idle_tip_off: IdleTipOff }               // {"motion","idleTipOff"}, Default = system/on
pub struct ScoreEntry { pub take: u64, pub jobs_completed: u32, pub date: String }     // {"take","jobsCompleted","date"}
```
`high_score_rank` serializes `None` as `null` (never skipped). `protocol.rs` may `pub use` the core types it references.

Commands (11; wire name = Rust fn name; argument keys as the frontend sends them — Tauri 2 maps Rust arg names to camelCase, so every arg name is a single word):
| command | args (wire keys) | Ok result (wire) | errors (rejected string) |
| --- | --- | --- | --- |
| `new_game` | — | `Snapshot` | — |
| `resume_game` | — | `Snapshot` \| `null` | — |
| `swap` | `a: Cell`, `b: Cell` | `SwapResult` | `"no game in progress"`, core `SwapError` Display |
| `tip_off` | — | `TipOffResult` | `"no game in progress"`, core `ActionError` Display |
| `idle_hint` | — | `Hint` \| `null` | — |
| `next_job` | — | `Snapshot` | `"no game in progress"`, core `ActionError` Display |
| `snapshot` | — | `Snapshot` \| `null` | — |
| `high_scores` | — | `ScoreEntry[]` | — |
| `get_settings` | — | `Settings` | — |
| `set_settings` | `settings: Settings` | `Settings` | — |
| `record_play_time` | `seconds: u64` | `Snapshot` \| `null` | — |

Every command fn returns `Result<T, String>` (lock poisoning → `Err("state lock poisoned")`), takes `state: tauri::State<'_, std::sync::Mutex<Session>>`, locks, delegates to one `Session` method, and contains no rules. `new_game` passes `clock::random_seed()`; `swap` passes `clock::now_iso8601()` as the score date.

Session behaviour (`Session { dir: PathBuf, game: Option<GameState> }`; `Session::new(dir)`, plus a test constructor taking an initial `GameState`):
- `new_game(seed)`: replace the in-memory game with `GameState::new(seed)` (an abandoned unfinished game is NOT scored); autosave; return snapshot.
- `resume_game()`: `persist::load_save(dir)`; if `Some`, it replaces the in-memory game and its snapshot is returned (phase preserved, e.g. `jobComplete`); if `None`, return `None`, in-memory game unchanged.
- `swap(a, b, date)`: no game → `Err("no game in progress")`; core error → `Err(e.to_string())`. On Ok: if resulting phase is `gameOver` run the game-over lifecycle and set `high_score_rank`, else `high_score_rank = None` and autosave.
- `tip_off()`: no game / core error → Err; autosave; result = core `TipOff` fields + post-tip snapshot.
- `idle_hint()`: `Some(Hint)` only when a game exists AND its phase is `playing` AND `hint()` is `Some`; else `None`. No state change, no save.
- `next_job()`: no game / core error → Err; autosave; return snapshot.
- `snapshot()`: in-memory game's snapshot or `None`. Works on a finished (`gameOver`) game.
- `high_scores()` → `persist::load_scores(dir)`; `get_settings()` → `persist::load_settings(dir)`; `set_settings(s)` → `persist::write_settings(dir, &s)` then return `s`.
- `record_play_time(seconds)`: no game → `None` (no-op). Else `set_time_played_ms(stats.time_played_ms.saturating_add(seconds.saturating_mul(1000)))`; autosave unless phase is `gameOver`; return snapshot. Works on a finished game.
- Autosave = `persist::write_save(dir, game)`, performed only when the game's phase is NOT `gameOver` (any of `playing`, `jobComplete`). A save written in `jobComplete` resumes in `jobComplete`.
- Game-over lifecycle (only the `swap` whose result reaches `gameOver`): entries = `load_scores`; `rank = persist::insert_score(&mut entries, ScoreEntry { take: game.take(), jobs_completed: game.stats().jobs_completed, date })`; `write_scores`; `delete_save`; return `rank`. The finished game stays in memory until the next `new_game` (or a successful `resume_game`); no save is ever written for it, so `resume_game` after relaunch returns `None`.
- Write failures (I/O errors from `write_*`/`delete_save`) never fail a command: report with `eprintln!` and return the normal result.

Persistence (`persist.rs`, functions over `dir: &Path`; filenames `save.json`, `scores.json`, `settings.json`; `pub const FILE_VERSION: u32 = 1`):
```rust
pub fn load_save(dir: &Path) -> Option<GameState>
pub fn write_save(dir: &Path, game: &GameState) -> std::io::Result<()>
pub fn delete_save(dir: &Path) -> std::io::Result<()>              // Ok(()) when absent
pub fn load_scores(dir: &Path) -> Vec<ScoreEntry>                   // default: empty
pub fn write_scores(dir: &Path, entries: &[ScoreEntry]) -> std::io::Result<()>
pub fn load_settings(dir: &Path) -> Settings                         // default: Settings::default()
pub fn write_settings(dir: &Path, settings: &Settings) -> std::io::Result<()>
pub fn insert_score(entries: &mut Vec<ScoreEntry>, entry: ScoreEntry) -> Option<usize>
```
- On-disk JSON: `save.json` = `{"version":1,"game":<GameState serde>}`; `scores.json` = `{"version":1,"entries":[ScoreEntry]}`; `settings.json` = `{"version":1,"motion":"system","idleTipOff":"on"}`.
- Load: missing file, unreadable file, invalid JSON, missing/non-`1` `version`, or a body that fails to deserialize ⇒ the default (`None` / empty / `Settings::default()`). Never panic.
- Write: `create_dir_all(dir)`, write `<name>.tmp`, then `rename` onto `<name>` (atomic replace).
- `insert_score`: table sorted by `take` descending, max 10 entries; the new entry goes after every existing entry with `take >=` its take; truncate to 10; return `Some(index)` if the entry is in the table, else `None` (entries unchanged when it does not place). With fewer than 10 entries every game places.

Clock (`clock.rs`, std only):
- `iso8601_from_unix(secs)` → UTC `YYYY-MM-DDTHH:MM:SSZ` (civil-from-days algorithm). Known values: `0` → `1970-01-01T00:00:00Z`; `951782400` → `2000-02-29T00:00:00Z`; `1798761600` → `2027-01-01T00:00:00Z`.
- `now_iso8601()` = `iso8601_from_unix(SystemTime::now() secs since UNIX_EPOCH)`.
- `random_seed()`: hash `SystemTime::now()` nanos with `std::collections::hash_map::RandomState::new().build_hasher()`, then mask to 53 bits (`& ((1u64 << 53) - 1)`) so the seed survives JS `Number` exactly.

Managed state (in `run()`'s `setup`): `let dir = app.path().app_data_dir()?;` (`tauri::Manager` in scope), then `app.manage(std::sync::Mutex::new(Session::new(dir)))`. Persist functions create the dir on write. App (non-plugin) commands need no capability entry: leave `src-tauri/capabilities/default.json` unchanged.

### Protocol fixtures (`protocol/fixtures/`, exactly these 10 files)
| file | content (wire JSON) |
| --- | --- |
| `commands.json` | array of `{"name": string, "args": [string], "result": "<fixture filename>"}`, one per command, in the command-table order above |
| `script.json` | a `MoveScript` containing all 11 step kinds at least once (hand-built; need not be a replayable game) |
| `snapshot-playing.json` | `Snapshot`, phase `playing` |
| `snapshot-job-complete.json` | `Snapshot`, phase `jobComplete` |
| `snapshot-game-over.json` | `Snapshot`, phase `gameOver` |
| `swap-result.json` | `SwapResult` whose script tail is `[{"kind":"gameOver"}]`, snapshot phase `gameOver`, `highScoreRank` a number |
| `tip-off-result.json` | `TipOffResult` |
| `hint.json` | `Hint` |
| `settings.json` | `Settings` (non-default values, e.g. `reduced` / `off`) |
| `scores.json` | `ScoreEntry[]` with ≥2 entries |

`commands.json` `result` mapping: `new_game`→`snapshot-playing.json`, `resume_game`→`snapshot-job-complete.json`, `swap`→`swap-result.json`, `tip_off`→`tip-off-result.json`, `idle_hint`→`hint.json`, `next_job`→`snapshot-playing.json`, `snapshot`→`snapshot-game-over.json`, `high_scores`→`scores.json`, `get_settings`→`settings.json`, `set_settings`→`settings.json`, `record_play_time`→`snapshot-game-over.json`. `args`: `swap`→`["a","b"]`, `set_settings`→`["settings"]`, `record_play_time`→`["seconds"]`, all others `[]`.

Rules:
- Boards in fixtures are full 8×8 and include at least one `charged` stone and one `masterKey`.
- Every number ≤ 9007199254740991 (2^53−1).
- Fixtures must pass `pnpm format:check`: after authoring run `pnpm exec prettier --write protocol/fixtures`. Both sides compare PARSED values, never bytes.
- Rust side (`protocol.rs` tests): helper reads `Path::new(env!("CARGO_MANIFEST_DIR")).join("../protocol/fixtures").join(name)` into `serde_json::Value`; each test builds the value in Rust from core/protocol types and asserts `serde_json::to_value(&built).unwrap() == fixture`; one test per fixture file except `commands.json`; also assert each fixture deserializes back into its Rust type. Author fixture JSON by serializing the Rust-built value (temporary print), then prettier. The source must contain the literal `protocol/fixtures`.
- Rust side (`lib.rs` test `command_table_matches_commands_json`): the set of `(name, sorted args)` in `commands.json` equals the set from `COMMANDS`, and every `result` names an existing file in `protocol/fixtures/`.
- TS side (`src/api.test.ts`): static JSON imports `from '../protocol/fixtures/<file>.json'` (literal `protocol/fixtures`). A test-side table typed `Record<keyof typeof api, () => Promise<unknown>>` calls every wrapper with sample args (the type forces one entry per wrapper). For each wrapper, with `mockIPC((cmd, args) => …)` recording calls: the invoked `cmd` is a `commands.json` name; the sorted `Object.keys(args ?? {})` equals that entry's sorted `args`; the mock returns the fixture named by the entry's `result`; the wrapper resolves `toEqual` that fixture. The set of invoked names equals the set of `commands.json` names. Plus: a rejected invoke propagates (`rejects.toBe('backend error')`); `resume_game`, `idle_hint`, `snapshot`, `record_play_time` pass a mocked `null` through. `clearMocks()` in `afterEach`.

### Frontend (`src/api.ts`)
- `import { invoke } from '@tauri-apps/api/core';` Exports TS types mirroring the wire: `Color`, `StoneKind`, `Stone` (union: `{ color: Color; kind: 'plain' | 'charged' } | { kind: 'masterKey' }`), `Cell`, `Board` (`{ rows: (Stone | null)[][] }`), `Phase`, `Stats`, `Snapshot`, `ClearCause`, `FallMove`, `Step` (discriminated union on `kind`, 11 members), `Wave`, `MoveScript`, `SwapResult`, `TipOffResult`, `Hint`, `Motion`, `IdleTipOff`, `Settings`, `ScoreEntry`.
- `export const api = { … }` with exactly 11 wrappers: `newGame()`, `resumeGame()`, `swap(a, b)`, `tipOff()`, `idleHint()`, `nextJob()`, `snapshot()`, `highScores()`, `getSettings()`, `setSettings(settings)`, `recordPlayTime(seconds)`; each `return invoke<T>('<snake_name>', {…keys})` (no second argument for no-arg commands). Nullable results typed `T | null`.
- `src/main.ts` becomes exactly a placeholder: one comment line `// Placeholder UI entry point; the game UI arrives in Milestone 4.` and `export {};`. It does not import `./api`. `src/main.test.ts` is deleted.

## Constraints
- `src-core`: the ONLY change is deleting `greeting` and its tests from `src-core/src/lib.rs`. No other core edits, no new core API.
- Shell contains no game rules: phase checks, scoring, cost, legality all come from core calls.
- No new Cargo or npm dependencies (no `tempfile`, `chrono`, `rand`, `@types/node`).
- Do not edit `src-tauri/tauri.conf.json` (CSP stays `default-src 'self'; style-src 'self' 'unsafe-inline'`), `src-tauri/capabilities/default.json`, `tsconfig.json`, `vite.config.ts`, `eslint.config.mjs`, `.prettierrc.json`, `.github/`, `docs/branding/`, `docs/sources/`.
- `src/api.ts` is the only file importing `@tauri-apps/api` (tests may import `@tauri-apps/api/mocks`).
- Persistence code takes a directory path; tests use a unique temp dir under `std::env::temp_dir()` (e.g. `jewel-thief-test-<process id>-<test name>`), created fresh and removed at the end. Never touch the real app data dir in tests.
- No `#[allow(dead_code)]` / `#[allow(clippy::…)]` to pass gates; test-only helpers go under `#[cfg(test)]`.
- Gates (all must pass at each phase end): `cargo fmt` (width 132), `clippy -D warnings`, `cargo test --workspace`, `pnpm lint`, `pnpm typecheck`, `pnpm format:check`, `pnpm test`, `pnpm build`.

## Assumptions
- Tauri 2 converts Rust command argument names to camelCase on the JS side; single-word names make this moot.
- `tauri::Manager::path().app_data_dir()` returns the per-app data dir for identifier `io.github.jambolo.jewelthief`.
- Starting a new game while one is unfinished abandons it unscored.
- Game over can occur only as the result of `swap` (core: `tip_off`/`next_job` never yield `gameOver`).
- Reaching `gameOver` in a test: either (a) unit-test the lifecycle with a `GameState` deserialized from `serde_json::to_value(&GameState::new(s))` with `["phase"]` set to `"gameOver"`, injected via the test constructor; and/or (b) end-to-end, search a small seed range inside the test for a `GameState::with_board(seed, crafted_board, 1)` whose single legal swap yields `gameOver`, asserting one is found.

## Out of scope
- Any game UI, rendering, animation, input handling, job copy (Milestone 4).
- Core rule changes or tuning.
- CI workflow changes, packaging, icons.
- Migration of older file versions (only version 1 exists).

## Definition of Done (project)
```dod
# rust format
cmd: cargo fmt --all --check
expect: exit 0
# frontend build
cmd: pnpm build
expect: exit 0
# clippy
cmd: pnpm build >/dev/null && cargo clippy --workspace --all-targets -- -D warnings
expect: exit 0
# rust tests
cmd: pnpm build >/dev/null && cargo test --workspace
expect: exit 0
# frontend tests
cmd: pnpm test
expect: exit 0
# frontend lint and types
cmd: pnpm lint && pnpm typecheck
expect: exit 0
# frontend format
cmd: pnpm format:check
expect: exit 0
# protocol fixtures shared
cmd: [ "$(grep -rl 'protocol/fixtures' src-tauri/src src-tauri/tests 2>/dev/null | wc -l)" -ge 1 ] && [ "$(grep -rl 'protocol/fixtures' src 2>/dev/null | wc -l)" -ge 1 ] && echo shared
expect: shared
# template sample removed
cmd: grep -rli greet src src-tauri/src src-core/src index.html | wc -l
expect: 0
# fixture set
cmd: ls protocol/fixtures | LC_ALL=C sort | paste -sd' '
expect: commands.json hint.json scores.json script.json settings.json snapshot-game-over.json snapshot-job-complete.json snapshot-playing.json swap-result.json tip-off-result.json
# command names
cmd: node -e "console.log(require('./protocol/fixtures/commands.json').map((c) => c.name).sort().join(' '))"
expect: get_settings high_scores idle_hint new_game next_job record_play_time resume_game set_settings snapshot swap tip_off
# command table test passes
cmd: pnpm build >/dev/null && cargo test -p jewel-thief --lib command_table_matches_commands_json 2>&1 | grep -c 'command_table_matches_commands_json ... ok'
expect: 1
# CSP unchanged
cmd: git diff 4c0aef9007ff5cc2fe722a4f216a42c6e6a5f639 -- src-tauri/tauri.conf.json src-tauri/capabilities/default.json | wc -l
expect: 0
# core untouched except greeting removal
cmd: git diff --name-only 4c0aef9007ff5cc2fe722a4f216a42c6e6a5f639 -- src-core | paste -sd' '
expect: src-core/src/lib.rs
# app launches
manual: `pnpm tauri dev` opens the window showing the jewel-thief placeholder; from devtools `window.__TAURI_INTERNALS__.invoke('new_game')` resolves a snapshot, and after closing and relaunching `invoke('resume_game')` resolves the same board.
```
