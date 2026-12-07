# jewel-thief-m1 — Ledger

Single source of truth for execution state. Sections are owned by different agents —
the planner seeds Plan + Phases; the decomposer fills Steps per phase; the supervisor
updates Steps and appends Revisions.

## Plan
- plan-name: jewel-thief-m1
- current-phase: done
- working-branch: milestone/1-core-board
- starting-commit: d5066ed7d538e99693c9717309f63be37d1c6775
- default-branch: none
- artifacts-dir: docs/

## Phases
| Phase | Status  | Notes |
|------:|---------|-------|
| 1     | complete |       |

## Steps
| id | phase | status | files | commit | tokens | tool_uses | wall_s | retries |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| p1-01 | 1 | done | Cargo.lock, docs/jewel-thief-m1-p1-01-report.md, src-core/Cargo.toml, src-core/src/board.rs, src-core/src/game.rs, src-core/src/generate.rs, src-core/src/lib.rs, src-core/src/matching.rs, src-core/src/moves.rs, src-core/src/resolve.rs, src-core/src/rng.rs, src-core/src/script.rs | 7b7823ca16ab | 26148 | 14 | 56 | 0 |
| p1-02 | 1 | done | docs/jewel-thief-m1-p1-02-report.md, src-core/src/matching.rs | 695baf77077d | 17380 | 6 | 40 | 0 |
| p1-03 | 1 | done | docs/jewel-thief-m1-p1-03-report.md, src-core/src/moves.rs | b1b0945a236e | 18313 | 6 | 41 | 0 |
| p1-04 | 1 | done | docs/jewel-thief-m1-p1-04-report.md, src-core/src/script.rs | defb26a0b59f | 18916 | 6 | 40 | 0 |
| p1-05 | 1 | done | docs/jewel-thief-m1-p1-05-report.md, src-core/src/generate.rs | 9ad2d2fbd0cd | 14979 | 6 | 27 | 0 |
| p1-06 | 1 | done | docs/jewel-thief-m1-p1-06-report.md, src-core/src/resolve.rs | 568d06a2b54a | 19032 | 7 | 43 | 0 |
| p1-07 | 1 | done | docs/jewel-thief-m1-p1-07-report.md, src-core/src/game.rs | 97726a86326d | 20626 | 7 | 38 | 0 |
| p1-08 | 1 | done | docs/jewel-thief-m1-p1-08-report.md, src-core/examples/selfplay.rs | df27010f280d | 16225 | 6 | 35 | 0 |

### Phase 1 notes
- Graph: wave A p1-01 (gate: deps, lib.rs mods/pub use, all types) → wave B p1-02 matching ∥ p1-03 moves ∥ p1-04 script replay → wave C p1-05 generate (needs 02,03) ∥ p1-06 resolve (needs 02) → wave D p1-07 game (needs 04,05,06) → wave E p1-08 selfplay example (needs 07). p1-06 may launch as soon as p1-02 is done.
- Scopes pairwise disjoint within each wave. Shared hotspots (src-core/Cargo.toml, Cargo.lock, lib.rs) are touched only by p1-01.
- p1-03 deliberately does not use crate::matching (private run helper) so it parallels p1-02; acceptance asserts no `crate::matching` in moves.rs.
- Formatting env fact: the repo's max_width=132 comes from /home/john/projects/rustfmt.toml (outside the repo). Worktrees outside /home/john/projects would format at width 100 and fail the root `cargo fmt --all --check`. Every step formats/checks with `-- --config max_width=132`, which is equivalent either way; still prefer worktrees under /home/john/projects. Phase DoD runs plain `cargo fmt --all --check` from the repo root.
- Bootstrap: none required. Optional: shared CARGO_TARGET_DIR speeds builds (cargo locks serialize concurrent builds).
- Cross-step couplings: resolve (p1-06) Fall/Spawn orderings must match replay (p1-04) semantics — both steps carry the same ordering text; mismatch surfaces in p1-07 tests / p1-08 selfplay. p1-08 reports fail (no library edits) if selfplay finds a library violation → revise the owning library step.
- Emergent contracts beyond the brief: Board::empty(), Board derives Copy+Default; ReplayError variants OutOfBounds(Cell), ClearEmpty(Cell), FallFromEmpty(Cell), FallOntoOccupied(Cell), SpawnOntoOccupied(Cell), SpawnLengthMismatch; GameState getters board()/rng()/seed()/phase()/counters() (Phase, Counters are Copy). Test-board recipe Color::ALL[(col+row)%3] = no runs, no legal swap (verified by brute force).

## Revisions
