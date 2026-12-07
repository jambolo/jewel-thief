# jewel-thief-m2 — Ledger

Single source of truth for execution state. Sections are owned by different agents —
the planner seeds Plan + Phases; the decomposer fills Steps per phase; the supervisor
updates Steps and appends Revisions.

## Plan
- plan-name: jewel-thief-m2
- current-phase: 3
- working-branch: milestone/2-specials-scoring
- starting-commit: b35cc4299dc86b551155390ee557736cde223740
- default-branch: master
- artifacts-dir: docs/

## Phases
| Phase | Status  | Notes |
|------:|---------|-------|
| 1     | complete |       |
| 2     | complete |       |

## Steps
| id | phase | status | files | commit | tokens | tool_uses | wall_s | retries |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| p1-01 | 1 | done | docs/jewel-thief-m2-p1-01-report.md, src-core/src/board.rs, src-core/src/generate.rs, src-core/src/matching.rs, src-core/src/moves.rs | 80d1764f1451 | 28121 | 9 | 44 | 0 |
| p1-02 | 1 | done | docs/jewel-thief-m2-p1-02-report.md, src-core/src/lib.rs, src-core/src/tuning.rs | dbd0a83c6f67 | 17021 | 6 | 41 | 0 |
| p1-03 | 1 | done | docs/jewel-thief-m2-p1-03-report.md, src-core/src/game.rs, src-core/src/resolve.rs, src-core/src/script.rs | 8e80cd838fea | 22864 | 8 | 37 | 1 |
| p1-04 | 1 | done | docs/jewel-thief-m2-p1-04-report.md, src-core/src/lib.rs, src-core/src/specials.rs | 2e9af4d07597 | 16498 | 5 | 33 | 0 |
| p1-05 | 1 | done | docs/jewel-thief-m2-p1-05-report.md, src-core/src/game.rs, src-core/src/lib.rs, src-core/src/resolve.rs | dc9a16fd359a | 38695 | 12 | 82 | 0 |
| p1-06 | 1 | done | docs/jewel-thief-m2-p1-06-report.md, src-core/tests/rules_specials.rs | 5231b6f00af1 | 19132 | 6 | 45 | 0 |
| p1-07 | 1 | done | docs/jewel-thief-m2-p1-07-report.md, src-core/tests/rules_keys.rs | 73b1a68e6d74 | 22682 | 8 | 47 | 0 |
| p1-08 | 1 | done | docs/jewel-thief-m2-p1-08-report.md, src-core/tests/rules_match_scoring.rs | 39c8441fd604 | 16943 | 7 | 36 | 0 |
| p1-09 | 1 | done | docs/jewel-thief-m2-p1-09-report.md, src-core/tests/rules_blast_scoring.rs | d90a79ed5e6f | 21028 | 7 | 47 | 0 |
| p2-01 | 2 | done | docs/jewel-thief-m2-p2-01-report.md, src-core/src/game.rs, src-core/src/lib.rs, src-core/src/script.rs | fed682616c11 | 28211 | 10 | 50 | 0 |
| p2-02 | 2 | done | docs/jewel-thief-m2-p2-02-report.md, src-core/src/game.rs, src-core/src/game/rule_tests.rs | 862d1f77f530 | 23419 | 7 | 46 | 1 |
| p2-03 | 2 | done | docs/jewel-thief-m2-p2-03-report.md, src-core/examples/selfplay.rs | 2c972ab84fa3 | 21908 | 6 | 48 | 0 |
| p2-04 | 2 | done | docs/jewel-thief-m2-p2-04-report.md, src-core/examples/selfplay.rs | dc23426cbe1a | 20864 | 7 | 52 | 0 |

### Phase 1 notes
- Graph: wave A p1-01 (Stone enum, MatchGroup.runs, key legality, R05) || p1-02 (tuning.rs + lib.rs, R15/R16) || p1-03 (script Step variants + Clear-pattern fixes in resolve.rs/game.rs) -> wave B p1-04 (specials.rs + lib.rs, R08/R09; needs 01, 02) -> wave C p1-05 (engine: resolve.rs rewrite, game.rs job/take/haul/with_board, lib.rs re-exports; needs 01-04; gate) -> wave D p1-06 || p1-07 || p1-08 || p1-09 (integration tests in src-core/tests/, one file each).
- Scopes pairwise disjoint within each wave. lib.rs is touched by p1-02, p1-04, p1-05 only, serialized by depends_on, each via an apply block (anchors `pub mod script;`, `pub use resolve::{NoHooks, ResolveHooks};`, `pub use script::{FallMove, MoveScript, ReplayError, Step, Wave};`). resolve.rs/game.rs: p1-03 (Clear patterns only) then p1-05.
- Rule test registry coverage (phase DoD needs 17 rule ids + 7 examples): R05 p1-01; R15 R16 p1-02; R08 R09 p1-04; R01 R02 R03 R04 R10 p1-06; R06 R07 R12 R24 p1-07; R11 E1-E4 p1-08; R13 R14 E5 E6 E7 p1-09.
- Test steps p1-06..09 carry rule-derived worked examples (hand-verified by the decomposer). A failing test there means an engine defect: the worker reports fail without editing library code -> revise p1-05 (or the owning library step), not the test.
- Formatting: every step formats/checks with `-- --config max_width=132` (repo has no rustfmt.toml; width comes from /home/john/projects/rustfmt.toml). Phase DoD runs plain `cargo fmt --all --check` from the repo root.
- Bootstrap: none.
- Emergent contracts for phase 2 (pinned): `enum Stone { Plain(Color), Charged(Color), MasterKey }` with serde via private StoneRepr (into/try_from), `Stone::plain/charged`, `.color() -> Option<Color>`, `.kind()`, `.is_charged()`, `.is_master_key()`; `StoneKind { Plain, Charged, MasterKey }`. `MatchGroup.runs: Vec<Vec<Cell>>`. `specials::{special_for, run_middle, intersection, placement}` (Q11 = placement). `Tuning` fields match_points, len4, len5, cross, key_use, key_plain, key_charged, blast_plain, blast_charged, keylost, tip, target_base, target_step, target_scale_base, target_scale_step, mult_base_x2, mult_step_x2; methods multiplier_x2, haul_target, gain, group_score, unlock_score, keys_score, blast_score (no tip-off cost fn yet). `ClearCause { Match, Blast, Unlock, Keys }`; `ReplayError::CreateOntoOccupied(Cell)`; `Step::JobComplete` exists (unused until phase 2). `resolve::{Totals {job, take, haul} (no Default), match_wave, unlock_wave, keys_wave, resolve, resolve_swap}`; `resolve_swap` takes the pre-swap board and performs the swap. `GameState` gains job/take/haul fields (appended after counters) + getters and `#[doc(hidden)] with_board(seed, board, job)`; Tuning is not stored in GameState (swap uses Tuning::default()); Snapshot unchanged in phase 1 (phase 2 adds job/take/haul/haulTarget/stats).

### Phase 2 notes
- Graph: wave A p2-01 (game.rs API: Phase::JobComplete, Stats replaces Counters, Snapshot fields, phase_after_move, next_job, tip_off, hint, tip_cost, ActionError, TipOff; lib.rs + script.rs via apply block) -> wave B p2-02 (rule tests R17-R23, R25 in src-core/src/game/rule_tests.rs + apply-inserted `mod rule_tests;` in game.rs) || p2-03 (selfplay invariants, next job, --tuning) -> wave C p2-04 (selfplay --specials policy + coverage; needs p2-03).
- Scopes: wave B pairwise disjoint (game.rs+game/rule_tests.rs vs examples/selfplay.rs). selfplay.rs serialized p2-03 -> p2-04.
- Coupling: p2-02's apply anchors on the line `impl std::error::Error for SwapError {}` in game.rs; p2-01 is instructed to keep it verbatim and unique (checked by p2-01 acceptance).
- Between p2-01 and p2-03 the M1-era selfplay may fail at runtime on JobComplete (swap returns NotPlaying); expected, fixed by p2-03.
- Rule test registry: R17 R18 R19 R20 R21 R22 R23 R25 in p2-02 (child test module `game::rule_tests`, private field access); with phase 1's 17 ids => 25.
- Tip-off cost (Q10) lives in free fn `game::tip_cost(&Tuning, job)` (tuning.rs untouched); post-move phase decision (Q16) in private `game::phase_after_move(haul, target, impl FnOnce() -> bool)`.
- Formatting: steps check with `-- --config max_width=132`; phase DoD runs plain `cargo fmt --all --check` from the repo root.
- Bootstrap: none.
- Emergent contracts: `Stats { moves u32, take u64, jobs_completed u32, stones_taken u64, longest_chain u32, charged_made u32, keys_made u32, time_played_ms u64 }` camelCase; `Snapshot { board, phase, seed, job, take, haul, haul_target, stats }`; GameState fields `board, rng, seed, phase, job, haul, stats` (take only in stats); `ActionError { NotPlaying, NotJobComplete, NoLegalMove }`; `TipOff { a, b, cost }` (nominal cost); `next_job() -> Result<Snapshot, ActionError>`; `hint() -> Option<(Cell, Cell)>`; `set_time_played_ms(u64)`; `Counters` removed. selfplay --specials policy: r%4==0 uniform, else key swaps, else swaps whose post-swap match_groups make a special or include a charged stone, else uniform; non-specials picker sequence unchanged.

## Revisions

| phase | failed step | revision note | outcome |
| --- | --- | --- | --- |
| 1 | p1-03 | acceptance grep required single-line struct variants (`Detonate { cell: Cell }` etc.) that `cargo fmt --config max_width=132` expands to multiple lines, so grep count 3 vs 6 contradicts fmt-ok; work itself correct | corrected in flight: grep patterns now `^ *Detonate \{$`, `^ *Unlock \{$`, `^ *Create \{$`; retry |
| 2 | p2-02 | step R25 expected `v["board"].is_array()` but Board serializes as `{"rows":[[...]]}` (M1 behavior, brief silent); corrected in flight to `v["board"]["rows"]` is an array | corrected in flight, retry |
