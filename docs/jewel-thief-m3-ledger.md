# jewel-thief-m3 — Ledger

Single source of truth for execution state. Sections are owned by different agents —
the planner seeds Plan + Phases; the decomposer fills Steps per phase; the supervisor
updates Steps and appends Revisions.

## Plan
- plan-name: jewel-thief-m3
- current-phase: done
- working-branch: milestone/3-shell-protocol
- starting-commit: 4c0aef9007ff5cc2fe722a4f216a42c6e6a5f639
- default-branch: origin/master
- artifacts-dir: docs/

## Phases
| Phase | Status  | Notes |
|------:|---------|-------|
| 1     | complete | Wire contract, persistence, cleanup |
| 2     | complete | Session, commands, wiring |

## Steps
| id | phase | status | files | commit | tokens | tool_uses | wall_s | retries |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| p1-01 | 1 | done | docs/jewel-thief-m3-p1-01-report.md, src-core/src/lib.rs, src-tauri/Cargo.toml, src-tauri/src/lib.rs, src-tauri/src/main.rs, src-tauri/src/persist.rs, src-tauri/src/protocol.rs | 1b012310ce62 | 19403 | 8 | 145 | 0 |
| p1-02 | 1 | done | .prettierignore, docs/jewel-thief-m3-p1-02-report.md, index.html, src/main.test.ts, src/main.ts, src/styles.css | 3a690cb87d57 | 14410 | 7 | 16 | 0 |
| p1-03 | 1 | done | docs/jewel-thief-m3-p1-03-report.md, protocol/fixtures/commands.json, protocol/fixtures/hint.json, protocol/fixtures/scores.json, protocol/fixtures/script.json, protocol/fixtures/settings.json, protocol/fixtures/snapshot-game-over.json, protocol/fixtures/snapshot-job-complete.json, protocol/fixtures/snapshot-playing.json, protocol/fixtures/swap-result.json, protocol/fixtures/tip-off-result.json, src-tauri/src/protocol.rs | c731501e8d0f | 22259 | 7 | 203 | 0 |
| p1-04 | 1 | done | docs/jewel-thief-m3-p1-04-report.md, src-tauri/src/persist.rs | 43e58c09f268 | 25953 | 10 | 212 | 0 |
| p1-05 | 1 | done | docs/jewel-thief-m3-p1-05-report.md, src/api.test.ts, src/api.ts | 6d13d50253f2 | 19477 | 6 | 34 | 0 |
| p2-01 | 2 | done | docs/jewel-thief-m3-p2-01-report.md, src-tauri/src/clock.rs, src-tauri/src/lib.rs, src-tauri/src/session.rs | a8c6df6c426b | 13807 | 7 | 17 | 0 |
| p2-02 | 2 | done | docs/jewel-thief-m3-p2-02-report.md, src-tauri/src/clock.rs | dd4780f0a1c1 | 16800 | 8 | 178 | 0 |
| p2-03 | 2 | done | docs/jewel-thief-m3-p2-03-report.md, src-tauri/src/session.rs | 1420e9560632 | 22912 | 7 | 185 | 0 |
| p2-04 | 2 | done | docs/jewel-thief-m3-p2-04-report.md, src-tauri/src/commands.rs, src-tauri/src/lib.rs | 8cf134fb2f81 | 17216 | 7 | 35 | 0 |

### Phase 1 notes
- Graph: wave 1 = p1-01, p1-02 (parallel). wave 2 = p1-03, p1-04 (both depend on p1-01; parallel, disjoint: protocol.rs+fixtures vs persist.rs). wave 3 = p1-05 (depends on p1-02 and p1-03).
- Bootstrap (run in every worktree before launch): `pnpm install --frozen-lockfile && pnpm build` (dist/ must exist before any cargo build of src-tauri).
- Couplings:
  - Core `greeting` removal lives in p1-01 (not p1-02) because src-tauri/src/main.rs calls it; both must change in one commit to keep the workspace compiling.
  - src/main.ts placeholder lives in p1-02; p1-05 depends on it because dropping `api.greet` breaks typecheck while main.ts still calls it.
  - p1-01 creates src-tauri/src/persist.rs as a one-line `//!` stub so lib.rs can declare `pub mod persist;`; p1-04 fills it in (no lib.rs edit).
  - p1-01 creates protocol.rs `mod tests` with settings_default_wire_shape, swap_result_serializes_null_rank; p1-03 appends 9 `fixture_*` tests (phase DoD needs >= 9 `protocol::` tests).
  - commands.json is verbatim in p1-03's apply block (prettier-stable, md5 ebea92f6bbd6b9cef0df2d0b82434402).
  - p1-01 may omit `.invoke_handler(...)` if `generate_handler![]` (empty) fails to compile — check its deviations.
- Rust acceptance commands pass `-- --config max_width=132` to cargo fmt (worktrees may sit outside /home/john/projects); the phase DoD's plain `cargo fmt --all --check` relies on /home/john/projects/rustfmt.toml when run from the main checkout.
- Contracts for phase 2:
  - src-tauri/src/lib.rs: `pub mod persist; pub mod protocol;` + `pub fn run()` (Builder with empty or no invoke_handler, `.run(tauri::generate_context!())`). Phase 2 adds `clock`, `session`, `commands` modules, setup/managed state, handler list, `COMMANDS`, and test `command_table_matches_commands_json`.
  - protocol.rs types: SwapResult, TipOffResult, Hint, Motion, IdleTipOff, Settings, ScoreEntry (brief shapes). Test helper `fixture(name)` and builders live in protocol.rs `#[cfg(test)] mod tests` (private to that module).
  - persist.rs API exactly per brief (FILE_VERSION, load_/write_/delete_save, load_/write_scores, load_/write_settings, insert_score).

### Phase 2 notes
- Graph: wave 1 = p2-01 (lite, apply-only: lib.rs `pub mod clock; pub mod session;` + one-line stubs). wave 2 = p2-02 (clock.rs), p2-03 (session.rs) — parallel, disjoint. wave 3 = p2-04 (commands.rs + lib.rs wiring; depends on p2-02, p2-03).
- Bootstrap (run in every worktree before launch): `pnpm install --frozen-lockfile && pnpm build`.
- Couplings:
  - p2-01 owns the lib.rs module declarations so clock and session can be filled in parallel; p2-04 adds `pub mod commands;` itself.
  - p2-03 pins the Session API (signatures in its context); p2-04 calls exactly those. `set_settings` takes `&self`; `swap` takes `date: String`.
  - Game-over e2e test in p2-03: GameState::new(4) driven by find_legal_move/next_job reaches gameOver in ~110 iterations (decomposer-probed; all seeds 0..300 reach it).
- p2-04's acceptance runs the Rust gates (fmt, workspace clippy, workspace tests) plus the "command table" and "all commands registered" DoD items. Frontend gates and CSP diff are untouched by phase 2 (no step edits frontend/config files); the manual "app launches" item is for the supervisor/human.
- Rust acceptance commands pass `-- --config max_width=132` to cargo fmt (worktrees may sit outside /home/john/projects).
- manual DoD item `app launches`: confirmed by human 2026-12-06 (pnpm tauri dev opened window showing "jewel thief"; new_game printed seed and board; after relaunch resume_game printed the same seed and board). Automated items: 14/14 PASS.

## Revisions
