# jewel-thief — Project Plan

## Overview
- Product: Jewel Thief — noir match-3 puzzle game for adults (see `README.md`, `docs/branding/BRAND.md`).
- Mode: single untimed mode. Swap adjacent stones, match 3+, chain cascades, fill the haul to finish each job; game ends when no move remains.
- Target: desktop app (Windows, macOS, Linux) via Tauri 2. Mouse + keyboard. Single local player.
- Rules fidelity: gameplay rules and numbers follow `docs/RULES.md` (research notes on the classic untimed mode this game plays like). Where RULES.md is silent or its sources conflict, the interim choice in "Open rule questions" below applies until resolved. This plan restates every rule it needs; a milestone implements the rules as written in its own section.
- Presentation is Jewel Thief's own: vocabulary, art, copy, screens, motion. Never use another game's names, announcer lines, rank/badge names, stats-screen layout, transitions (no warp/space imagery), audio or art (BRAND.md §10).

## Architecture
- Repo layout (existing template):
  - `src-core/` — crate `jewel-thief-core`. ALL game rules and state. No Tauri, no I/O.
  - `src-tauri/` — crate `jewel-thief` (Tauri shell). Holds the live game in managed state (`Mutex`), exposes thin commands, owns file persistence. No rules.
  - `src/` — TypeScript UI (Vite, no framework). `src/api.ts` is the only module that imports `@tauri-apps/api`; it mirrors the shell's JSON protocol types.
  - `protocol/fixtures/` — golden JSON files for the shell protocol (every script step kind, snapshot per phase, command results, settings, scores, and `commands.json` listing each command name with its argument keys). Rust shell tests and Vitest tests both read these files; they are the single definition of the wire format.
  - `docs/branding/` — source of truth for tokens, fonts, gem SVGs, logos. Frontend copies what it ships into `src/assets/` (or imports via Vite); never edits `docs/branding/`.
- Game phase (core state, in every snapshot): `playing` | `jobComplete` | `gameOver`. `swap` and `tip_off` are valid only in `playing`; `next_job` only in `jobComplete`; anything else returns an error result and changes nothing.
- Data flow per move:
  1. UI sends `swap(a, b)` (cells as `{col,row}`).
  2. Core validates and resolves the whole move synchronously, returning a **move script**: ordered list of steps (`swap`, `revert`, `clear{cells,cause}`, `detonate{cell}`, `unlock{cell,color}`, `create{cell,special}`, `fall{moves}`, `spawn{cells,stones}`, `score{raw,gain,take,haul,chain}`, `jobComplete`, `gameOver`) plus the resulting state snapshot. One `clear` per match group, per detonation and per unlock (`cause` = `match` | `blast` | `unlock` | `keys`); one `score` per wave, closing the wave.
  3. UI animates the script step by step, then renders the snapshot as ground truth.
  4. Shell autosaves after every resolved command.
- Core API (shape, names indicative): `Game::new(seed)`, `Game::swap(a,b) -> MoveScript`, `Game::tip_off()` (one legal swap, applies penalty), `Game::peek_hint()` (free, for idle tip-off), `Game::next_job()`, `Game::snapshot()` (board, phase, seed, job, take, haul, haul target, stats), serde `Serialize/Deserialize` for full state including RNG.
- Shell commands (indicative): `new_game`, `resume_game`, `swap`, `tip_off`, `idle_hint`, `next_job`, `snapshot`, `high_scores`, `get_settings`, `set_settings`, `record_play_time`. Files in Tauri `app_data_dir`: `save.json`, `scores.json`, `settings.json`, each with a `version` field.
- Game-over lifecycle (shell): the command whose result reaches `gameOver` inserts the high-score entry, deletes `save.json`, returns `highScoreRank` (0-based position in the table, or null) with its result, and keeps the finished game in memory until `new_game`. `snapshot` and `record_play_time` keep working on the finished game. A relaunch after game over finds no save.
- Frontend modules (indicative): board view (DOM grid, one element per stone, SVG art), animator (plays move scripts with Web Animations API), input controller (click, drag, keyboard), HUD, screens (title, job intro, job complete, no way in + stats, high scores, settings), content (narration/job copy data).

## Techniques
- Deterministic core: seedable, serializable PRNG (e.g. `rand_chacha` with serde); same seed + same inputs ⇒ identical states and scripts. Resume restores RNG state exactly.
- Board generation: fill avoiding initial matches; regenerate until ≥1 legal move exists, so a fresh board is never game over. Refill stones are random (cascades allowed).
- Resolution loop, per wave: find all runs (≥3 same color, rows and columns) → group overlapping runs → decide special creation → build the clear set (matched cells plus the closure of detonations; cells receiving a new special are exempt) → clear and score → gravity → spawn → repeat while matches exist. Chain index `c` = 1 for the player's wave, +1 per cascade wave.
- Legal-move search: try every adjacent swap on a scratch board; any master key ⇒ a legal move exists.
- Rule decisions (canonical; interim where marked `Qn`, see "Open rule questions"):
  - Grid 8×8; 7 colors (Q13): ruby, sapphire, emerald, topaz, amethyst, aquamarine, diamond.
  - Legal swap: orthogonally adjacent and creates ≥1 match, or involves a master key. Illegal swap: script is `swap` then `revert`; no penalty (Q18).
  - Charged stone (special): created by a run of exactly 4, or by two runs of the same color sharing a cell (L/T/+). Keeps its color, matches normally. When cleared it detonates the 3×3 around itself; charged stones inside detonate in turn (chain, same wave); master keys inside are destroyed without effect.
  - Master key (special): created by a run of 5+ (takes precedence over charged, including a 5+ run crossing another run). Colorless; never part of a match.
  - Master key ⇔ colored stone: the two exchange cells, the key is consumed, every stone of that color is cleared (charged stones of that color detonate). This is wave `c` = 1; no run matching is evaluated in that wave; cascades follow as usual.
  - Master key ⇔ master key (Q4): every master key on the board is destroyed; no color is cleared.
  - Special placement (Q11): player's wave ⇒ the swapped stone's destination cell if in the group, else the other swapped cell if in the group; cascade ⇒ the intersection cell for L/T/+, else the run's middle cell; for even lengths the lower of the two middle cells in a column run, the left of the two in a row run.
  - A special created in a wave survives everything in that wave, including a detonation covering its cell, and does not detonate in that wave (Q12). A charged stone that is part of the creating match still detonates; the new special then occupies its placement cell.
- Scoring and tuning (one `Tuning` struct in core; all values are defaults; each `Qn` choice sits behind one `Tuning` field or one function so it can change in one place):
  - Per match group (Q1): 10 × c. Flat bonus, not multiplied by c: +20 if the group contains a run of 5+, else +10 if it contains a run of 4 or intersecting runs (Q9).
  - Master key use: 75 flat, +20 per plain stone and +60 per charged stone cleared by the unlock. Key ⇔ key: 75 flat, nothing per key (Q4).
  - Detonation (Q6): +20 per plain stone and +60 per charged stone destroyed by a blast. A stone scores once; stones of the triggering match score through the match only.
  - Master key destroyed by a blast: 0 (Q7).
  - raw = sum of the above for the wave. Job multiplier (Q2) = 1 + 0.5·(job − 1). gain = raw × (job + 1) / 2 in integer arithmetic, rounded down per wave (Q20). take += gain; haul += gain.
  - Haul target(job) (Q3) = (50 + 15n)(10 + 5n) with n = job − 1: 500, 975, 1600, 2375, …
  - Job completes when haul ≥ target after a move fully resolves (Q16); overflow discarded (Q5).
  - Tip-off button: cost = 50 × multiplier = 25 × (job + 1), taken from both take and haul, each floored at 0 (Q10); reveals one legal move. Idle tip-off after 16 s without input (Q14): free; toggle in settings.
- Job end (Q5): job-complete narration → next job intro → fresh board (same generation rules), haul reset. Leftover specials are dropped unscored.
- Game over ("No way in"): after a move fully resolves with haul below target and no legal move. If the haul target is reached, the job completes instead and the outgoing board is not checked (Q16). Stats then high-score check; save file deleted.
- Stats per game (Q8): take, jobs completed, stones taken (every destroyed stone, specials included), longest chain, charged stones made, master keys made, time played. Time played is measured by the frontend (paused while the window is hidden) and persisted via the shell.
- High scores: top 10 by take; entry = take, jobs completed, date. No name entry.
- Settings: motion (`system` | `reduced` | `full`), idle tip-off (`on` | `off`).
- Rendering: DOM + SVG + CSS custom properties from `tokens.css`; animation with WAAPI using `--jt-ease-stealth`; nothing bounces; matched stones flare once and go dark (no particles). Reduced motion ⇒ fades/instant moves only.
- Input: click-click swap; drag toward a neighbor; keyboard — arrow keys move a focus cursor, Enter/Space selects then swaps with the next arrow/Enter target, Escape cancels, `H` = tip-off.
- Job copy: hand-written list of the first 12 jobs (title + intro line) in a frontend data file; beyond that, procedural assembly from word lists (invented surnames, venues, security details), seeded by the snapshot's game seed + job number so a resumed game shows the same text.
- Tests: Rust unit tests in core, including one worked-example test per scoring rule; a core example binary `selfplay` that plays random legal moves across seeds and checks invariants; shell tests asserting serialization equals `protocol/fixtures/`; Vitest + jsdom for frontend with `api` mocked from the same fixtures. No browser/WebDriver e2e.

## Open rule questions
- Each row is a point where `docs/RULES.md` is silent, low-confidence or conflicting. The interim choice is what the milestones implement.
- Resolving a row (gameplay footage, shipped config values, the original manual — RULES.md §15): update RULES.md, this table, the `Tuning` default or function, its tests, and any DoD line that pins the value. Changes land between milestones, never during one.

| ID | Question | RULES.md | Interim choice | Alternatives |
|---|---|---|---|---|
| Q1 | How the chain index applies to scoring | §6.1, §15.3 | match = 10 × c; length bonuses and special points flat | (10 + bonus) × c and special points × c |
| Q2 | Job multiplier | §6.2 | 1 + 0.5·(job − 1) | × job number |
| Q3 | Haul targets and formula indexing | §7, §15.8 | (50+15n)(10+5n), n = job − 1, in multiplied points | n = job (first target 975) |
| Q4 | Master key ⇔ master key | §5.2, §15.9 | all keys on the board destroyed, no color clear, 75 raw | only the swapped pair destroyed; 0 raw |
| Q5 | Job end: board, leftover specials, overflow | §7, §15.4, §15.11 | fresh board, specials dropped unscored, overflow discarded | specials pay out before the new board; board carries over; overflow carries |
| Q6 | Points for stones destroyed by a blast | §5.1, §6.3 | 20 per plain stone, 60 per charged stone, flat | 10 × c per stone; none |
| Q7 | Points for a master key destroyed by a blast | §6.1 | 0 | 750 flat |
| Q8 | Chain records in stats | §9 | longest chain only | also most stones taken in one move |
| Q9 | Bonus for a charged stone made by L/T/+ | §5.1, §6.1 | +10, same as a run of 4 | none |
| Q10 | Tip-off penalty on the haul | §7, §8 | same amount as take: 50 × multiplier | 50 unmultiplied; none |
| Q11 | Where a created special is placed | §5.1 | swapped stone's cell, else intersection, else middle (lower/left for even lengths) | any matched cell |
| Q12 | New special inside a same-wave blast | unsourced | survives, does not detonate that wave | destroyed; detonates |
| Q13 | Number of stone colors | §2, §15.1 | 7 | 6; 8 |
| Q14 | Idle tip-off delay | §8 | 16 s | 10–20 s |
| Q15 | Generation and refill guarantees | §4.6, §15.7 | no initial matches, ≥1 legal move at deal, refill purely random | refill biased toward keeping a move available |
| Q16 | Haul fills mid-cascade; job complete vs no move | §7, §9 | job completes after the move fully resolves and wins over game over | complete at once; game over wins |
| Q17 | Master key zap order | §5.2, §15.10 | presentation only: sweep top to bottom | all at once |
| Q18 | Illegal swap feedback | §3, §15.6 | swap then revert, no penalty | no movement |
| Q19 | Points for creating a special beyond the length bonus | §5.1, §6.1 | none | flat creation bonus |
| Q20 | Rounding of fractional gain | unsourced | round down per wave | keep half points; round half up |

## Constraints
- Stack fixed: Rust 2024 workspace (`src-core`, `src-tauri`), Tauri 2, TypeScript + Vite, pnpm, Vitest/jsdom, ESLint, Prettier. No frontend framework; no rendering engine dependency.
- Core: no Tauri/I/O/clock dependencies; no `unsafe`; no panics on any reachable input (invalid cells or wrong phase ⇒ error result).
- Shell stays thin: translation + persistence only. Long work via `spawn_blocking` if ever needed.
- All gates green on every milestone: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm lint`, `pnpm typecheck`, `pnpm format:check`, `pnpm test`, `pnpm build`. `pnpm build` must precede any cargo command that compiles `src-tauri` (it embeds `dist/`).
- Rust line width 132 (workspace `rustfmt.toml`); Prettier config as in repo. `protocol/fixtures/*.json` must pass `pnpm format:check`; tests compare parsed JSON values, not bytes. `docs/branding/` and `docs/sources/` are excluded from Prettier (added to `.prettierignore` in Milestone 3), never reformatted.
- CSP stays restrictive (`default-src 'self'`); assets must load under it (no remote fonts; avoid `data:` URIs or allow them explicitly in CSP for images/fonts only).
- Brand: follow `docs/branding/BRAND.md` (vocabulary §3.2, voice §3.1, colors §5, type §6, motion §8, differentiation §10). Narration: no exclamation marks, no emoji. UI controls use plain language.
- Accessibility: stones distinguishable by cut (shape) not only color; keyboard-playable; respect `prefers-reduced-motion`.
- Persistence robustness: missing/corrupt/old-version files are ignored (fresh defaults), never crash.

## Out of scope
- Mobile (iOS/Android), touch input, web/WASM build.
- Audio (music, SFX, voice).
- Other modes (timed, puzzle, endless variants), reshuffle, online features, accounts, achievements/ranks.
- Release engineering: version bumps, signing, store listings, CD changes.
- E2E browser/WebDriver automation.
- Resolving the open rule questions (research task outside this plan); the plan only keeps each one cheap to change.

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
# frontend lint
cmd: pnpm lint
expect: exit 0
# frontend typecheck
cmd: pnpm typecheck
expect: exit 0
# frontend format
cmd: pnpm format:check
expect: exit 0
# frontend tests
cmd: pnpm test
expect: exit 0
# selfplay with specials
cmd: cargo run -q -p jewel-thief-core --example selfplay -- --seeds 200 --moves 2000 --specials
expect: selfplay ok seeds=200 specials=yes
# rule numbers
cmd: cargo run -q -p jewel-thief-core --example selfplay -- --tuning
expect: tuning match=10 len4=10 len5=20 cross=10 key=75/20/60 blast=20/60 keylost=0 tip=50 mult_x2=2,3,4,5 targets=500,975,1600,2375
# protocol fixtures shared
cmd: [ "$(grep -rl 'protocol/fixtures' src-tauri/src src-tauri/tests 2>/dev/null | wc -l)" -ge 1 ] && [ "$(grep -rl 'protocol/fixtures' src 2>/dev/null | wc -l)" -ge 1 ] && echo shared
expect: shared
# template sample removed
cmd: grep -rli greet src src-tauri/src src-core/src index.html | wc -l
expect: 0
# full playthrough
manual: in `pnpm tauri dev`, from the title screen take a job, complete at least 2 jobs using click, drag and keyboard swaps, create and use a charged stone and a master key, use a tip-off, quit, relaunch, continue the same game, play to No way in, see stats and the high-score table updated
# brand and motion
manual: screens follow BRAND.md (ink background, monochrome chrome, Bodoni/Inter, stealth easing, no bounce); with reduced motion set, moves resolve without travel animation
```

## Milestone 1 — Core board engine
- slug: core-board
- objective: deterministic, fully tested rules engine for plain stones: board, generation, swaps, matching, cascades, move scripts, legal-move search, no-move detection, state serialization.
- scope: `src-core/` only.
- deliverables: core board/game types; seeded generation; swap validation and full resolution producing a move script; legal-move finder; game phase and game-over detection; serde round-trip of full state incl. RNG; `src-core/examples/selfplay.rs` (flags `--seeds N --moves M`, `--seed S --digest`); unit tests. Template `greeting` may remain until Milestone 3.
- depends-on: nothing
- definition-of-done:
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
  ```
- planner-context: |
    Project: Jewel Thief, a noir match-3 desktop game (Tauri 2). Workspace crates: `src-core` (crate
    `jewel-thief-core`, all rules, no Tauri/I/O/clock, no unsafe, no panics on reachable input) and
    `src-tauri` (thin shell, not touched in this milestone). Rust 2024, max line width 132,
    `cargo fmt` + `cargo clippy -D warnings` must pass.
    This milestone builds the plain-stone engine only (no specials, no scoring, no jobs — Milestone 2
    adds those, so leave clean extension points: stone kind enum with room for specials, a step enum
    with room for more step kinds, a phase enum with room for `jobComplete`, a resolution loop with
    a hook for special creation/effects and for scoring per match group).
    Rules:
    - Grid 8 columns × 8 rows, cells addressed `{col,row}`, row 0 at top. 7 colors: ruby, sapphire,
      emerald, topaz, amethyst, aquamarine, diamond.
    - Seedable, serializable PRNG (e.g. rand_chacha with serde). Same seed + same inputs ⇒ identical
      states and scripts. Full game state (board, RNG, seed, phase, counters) round-trips through
      serde JSON and continues identically.
    - Generation: board has no matches and ≥1 legal move (regenerate until true). A fresh board is
      therefore never game over.
    - Legal swap: orthogonally adjacent cells and the swap creates ≥1 run of ≥3 same color in a row
      or column. Illegal swap (incl. non-adjacent or out-of-bounds — return an error for invalid
      cells, a `swap`+`revert` script for adjacent non-matching): board unchanged.
    - Resolution: clear all runs simultaneously (overlapping runs of one color form one match
      group and clear together), stones fall straight down, new random stones spawn from the top,
      repeat while runs exist. Chain index c = 1 for the player's wave, +1 per cascade wave; record
      the longest chain.
    - Phase: `playing` | `gameOver` (Milestone 2 adds `jobComplete`). `swap` outside `playing`
      returns an error and changes nothing.
    - Move script: ordered steps the UI will animate — swap, revert, clear{cells} (one per match
      group), fall{(from,to)…}, spawn{cells, colors}, gameOver — plus the resulting snapshot
      (board, phase, seed, counters). Steps grouped per wave.
    - Legal-move search returns one legal swap or none; phase becomes `gameOver` when none exists
      after a move resolves.
    - `src-core/examples/selfplay.rs`: `--seeds N --moves M` plays random legal moves for seeds
      0..N (stopping a seed at game over), checking after each move: board full, no runs at rest,
      script replay reproduces the snapshot, serde round-trip mid-game continues identically, and
      game over iff no legal move. Prints exactly `selfplay ok seeds=N` and exits 0, else prints the
      violation and exits non-zero. `--seed S --moves M --digest` prints one stable hex digest of the
      final state.
    Out of scope here: specials, scoring, haul/jobs, tip-off, persistence files, shell, UI.

## Milestone 2 — Specials, scoring and jobs
- slug: specials-scoring
- objective: complete game rules in core: charged stones, master keys, scoring, haul and job progression, tip-off, stats, game over.
- scope: `src-core/` only.
- deliverables: special creation/placement/effects with chaining; `Tuning` struct with the defaults below; per-match-group scoring; take/haul/job state and `jobComplete` phase; job completion and fresh-board next job; tip-off (paid) and free hint peek; per-game stats; extended move-script steps; selfplay `--specials` and `--tuning`; one worked-example unit test per rule below.
- depends-on: 1
- definition-of-done:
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
  ```
- planner-context: |
    Project: Jewel Thief, noir match-3 desktop game. Crate `jewel-thief-core` (`src-core/`) holds all
    rules; no Tauri/I/O/clock, no unsafe, no panics on reachable input; fmt + clippy -D warnings.
    Milestone 1 delivered: 8×8 board of 7 colors, seeded serializable PRNG, generation (no matches,
    ≥1 legal move), swap validation, cascade resolution with chain index c (1 = player's wave, +1 per
    cascade), phase (`playing` | `gameOver`), move script steps (swap, revert, clear per match
    group, fall, spawn, gameOver) + snapshot, legal-move search, serde round-trip, and
    `examples/selfplay.rs` (`--seeds N --moves M`, `--seed S --digest`). Read the existing code
    first and extend it.
    The rules below are canonical for this milestone. Several are interim choices that may change
    later (marked Q-numbers refer to the project plan's open-question table): keep every number in
    one `Tuning` struct and every marked behaviour behind one `Tuning` field or one function, so a
    later change touches one place plus its tests.
    Specials:
    - Charged stone: created by a run of exactly 4, or two runs of the same color sharing a cell
      (L/T/+). Keeps its color; matches normally. When cleared it detonates the 3×3 around itself
      (incl. itself); charged stones inside detonate in turn within the same wave; master keys
      inside are destroyed without effect.
    - Master key: created by a run of 5+ (precedence over charged, incl. a 5+ run crossing another
      run). Colorless, never part of a run. A master key on the board always counts as a legal move.
    - Master key ⇔ colored stone: always legal. The two exchange cells, the key is consumed, every
      stone of that color is cleared (charged stones of that color detonate). This is wave c = 1;
      no run matching is evaluated in that wave; gravity, spawn and cascades follow as usual.
    - Master key ⇔ master key (Q4): always legal. Every master key on the board is destroyed; no
      color is cleared.
    - Placement (Q11): player's wave ⇒ the swapped stone's destination cell if in the group, else
      the other swapped cell if in the group; cascades ⇒ intersection cell for L/T/+, else the
      run's middle cell; even length ⇒ the lower of the two middle cells in a column run, the left
      of the two in a row run.
    - Same-wave ordering (Q12): a special created in a wave survives everything in that wave,
      including a detonation covering its cell, and does not detonate in that wave. A charged stone
      that is part of the creating match still detonates; the new special occupies its placement
      cell afterwards.
    Scoring, per wave with chain index c:
    - Match group (Q1): 10 × c. Flat bonus, not multiplied by c: +20 if the group contains a run of
      5+, else +10 if it contains a run of 4 or intersecting runs (Q9). No other creation bonus
      (Q19).
    - Master key use: 75 flat, +20 per plain stone and +60 per charged stone cleared by the unlock.
      Key ⇔ key: 75 flat, nothing per key.
    - Detonation (Q6): +20 per plain stone and +60 per charged stone destroyed by a blast. A stone
      scores once; stones of the triggering match score through the match only.
    - Master key destroyed by a blast: 0 (Q7).
    - raw = sum for the wave. Job multiplier (Q2) = 1 + 0.5·(job − 1), job starts at 1.
      gain = raw × (job + 1) / 2 in integer arithmetic, rounded down per wave (Q20).
      take += gain; haul += gain.
    - Worked examples (each must be a unit test): job 1, c = 1: run of 3 → 10, run of 4 → 20,
      run of 5 → 30. Job 1, c = 2, L of 3+3 → 30. Job 1, c = 1, run of 3 containing a charged
      stone whose blast destroys 6 other plain stones → 10 + 120 = 130. Job 1, key swap clearing
      9 plain stones and 1 charged stone whose blast destroys 8 other plain stones →
      75 + 180 + 60 + 160 = 475. Job 2, key swap clearing 6 plain stones → raw 195, gain 292.
    Jobs:
    - Haul target(job) (Q3) = (50 + 15n)(10 + 5n), n = job − 1: 500, 975, 1600, 2375.
    - After a move fully resolves (Q16): haul ≥ target ⇒ phase `jobComplete`, script step
      `jobComplete`, overflow discarded, and the outgoing board is not checked for game over.
      Otherwise no legal move ⇒ phase `gameOver`, script step `gameOver`.
    - Next job (Q5) is an explicit call valid only in `jobComplete`: job + 1, haul 0, fresh board
      by the generation rules (never game over), phase `playing`. Leftover specials are dropped
      unscored.
    - `swap`, tip-off in a phase other than `playing`, and next job outside `jobComplete`, return
      an error and change nothing.
    - Tip-off (paid, Q10): returns one legal swap; cost = 50 × multiplier = 25 × (job + 1), taken
      from both take and haul, each floored at 0. Example: job 3 costs 100. Free hint peek (for
      idle tip-off): returns one legal swap, no cost.
    - Stats per game (Q8): take, jobs completed, stones taken (every destroyed stone, specials
      included), longest chain, charged stones made, master keys made. (Time played is added by
      the frontend later; leave a field the shell can set.)
    Script and snapshot:
    - Script gains steps: detonate{cell}, unlock{cell,color} (master key activation), create{cell,
      special}, score{raw,gain,take,haul,chain} (one per wave, closing it), jobComplete. `clear`
      carries a cause (`match` | `blast` | `unlock` | `keys`) and is emitted once per match group,
      per detonation and per unlock.
    - Snapshot gains job, take, haul, haul target, stats; phase gains `jobComplete`.
    selfplay:
    - From this milestone the engine always runs the full rules and every invariant is always
      checked, including: take/haul arithmetic recomputed from each wave's script steps, phase
      transitions, and game over ⇔ (`playing` rules: haul below target and no legal move). Both
      modes call next job on job completion.
    - Without `--specials` the output stays exactly `selfplay ok seeds=N`.
    - `--specials` adds a move policy that sometimes prefers master-key swaps and swaps that would
      create or clear a special, and requires that across all seeds ≥1 charged stone and ≥1 master
      key were created and activated. Prints exactly `selfplay ok seeds=N specials=yes`.
    - `--tuning` prints exactly one line built from `Tuning::default()` and the multiplier and
      target functions for jobs 1–4, then exits 0:
      `tuning match=10 len4=10 len5=20 cross=10 key=75/20/60 blast=20/60 keylost=0 tip=50 mult_x2=2,3,4,5 targets=500,975,1600,2375`
      (`cross` = L/T/+ bonus; `key` = use/per plain/per charged; `blast` = per plain/per charged;
      `mult_x2` = twice the job multiplier.)
    Out of scope: persistence files, shell commands, UI, narration.

## Milestone 3 — Shell protocol and persistence
- slug: shell-protocol
- objective: expose the core through Tauri commands with a typed JSON protocol pinned by shared fixtures, and persist save, high scores and settings; replace the template greet sample.
- scope: `src-tauri/`, `protocol/fixtures/`, `src/api.ts` (+ its tests), `.prettierignore`, removal of greet sample in `src-core`, `src-tauri`, `src/`, `index.html`.
- deliverables: managed game state; commands for new game, resume, swap, tip-off, idle hint, next job, snapshot, high scores, settings get/set, record play time; protocol types serialized camelCase and mirrored in `src/api.ts`; `protocol/fixtures/` golden files read by both Rust and Vitest tests; file persistence in app data dir with versioned JSON and corruption tolerance; autosave after each resolved command; game-over lifecycle (score insertion, save deletion, rank returned, finished game kept in memory); api tests with mocked `invoke`. Frontend may be a minimal placeholder until Milestone 4.
- depends-on: 1, 2
- definition-of-done:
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
  ```
- planner-context: |
    Project: Jewel Thief, noir match-3 desktop game, Tauri 2. Architecture: `src-core`
    (`jewel-thief-core`, all rules, delivered by Milestones 1–2: `Game` with seeded serializable
    state, phase `playing` | `jobComplete` | `gameOver`, swap → move script + snapshot, paid
    tip-off, free hint peek, next job, stats, `Tuning`) → `src-tauri` (crate `jewel-thief`, thin
    shell) → `src/api.ts` (the ONLY frontend module that imports `@tauri-apps/api`; mirrors
    protocol types). Read the core's public API first.
    Shell:
    - Holds the live game in Tauri managed state (`Mutex`). Commands translate core types to JSON
      (serde camelCase) and contain no rules. Core errors (invalid cells, wrong phase) become
      command errors.
    - Commands (names may be refined): new_game (random seed), resume_game (from save, or none),
      swap(a,b) → script + snapshot + highScoreRank, tip_off → swap pair + snapshot, idle_hint →
      swap pair or none (free), next_job → snapshot, snapshot, high_scores, get_settings,
      set_settings, record_play_time(seconds) (adds to the game's time-played stat).
    - Snapshot carries: board (stones with color and special kind), phase, game seed (the frontend
      seeds job copy from it), job, take, haul, haul target, stats incl. time played.
    - Persistence in Tauri `app_data_dir`: `save.json` (full core state incl. RNG and stats),
      `scores.json` (top 10 by take: take, jobs completed, date ISO-8601), `settings.json`
      (motion: system|reduced|full, default system; idleTipOff: on|off, default on). Each file
      has a `version` field. Missing, corrupt or unknown-version files ⇒ defaults, never crash.
      Autosave after every command that changes game state, in any phase (a save taken in
      `jobComplete` resumes in `jobComplete`). Keep file logic testable without a running app
      (e.g. functions over a dir path, tested with a temp dir).
    - Game-over lifecycle: the command whose result reaches `gameOver` inserts the high-score
      entry, deletes the save, and returns `highScoreRank` (0-based position in the table, or null
      when the game did not place; null on every other result). The finished game stays in memory
      until new_game: `snapshot` and `record_play_time` keep working on it. resume_game after a
      relaunch finds no save.
    - Protocol fixtures: `protocol/fixtures/*.json` are the single definition of the wire format:
      one script containing every step kind, a snapshot per phase, each command's result,
      settings, scores, and `commands.json` (each command name with its argument keys as the
      frontend sends them). Rust tests build the same values and assert the serialized JSON value
      equals the fixture; they also assert `commands.json` matches a command table kept beside the
      `generate_handler!` list. Vitest tests read the same files: every `src/api.ts` wrapper must
      invoke a name and argument-key set listed in `commands.json`, every entry must have a
      wrapper, and fixture results are the mocked `invoke` return values. Both sides reference the
      directory by the literal path segment `protocol/fixtures` (a DoD check greps for it).
      Fixtures must pass `pnpm format:check`; compare parsed values, not bytes.
    - Also: persistence round-trip and corruption tests. `pnpm build` must run before cargo builds
      `src-tauri` (it embeds `dist/`).
    Frontend in this milestone: `src/api.ts` with typed wrappers for every command + Vitest tests
    as above; remove the template greet sample everywhere (core `greeting` and its tests, shell
    `greet` and `Greeting`, `src/main.ts` form, `index.html` markup, styles, tests) — a DoD check
    greps case-insensitively for `greet`. `src/main.ts` may be a minimal placeholder.
    `pnpm format:check` currently fails on files this project must not reformat: add
    `docs/branding/` and `docs/sources/` to `.prettierignore` (do not edit those files).
    Gates: cargo fmt, clippy -D warnings, cargo test, pnpm lint/typecheck/format:check/test/build;
    CSP stays `default-src 'self'`.

## Milestone 4 — Playable board UI
- slug: board-ui
- objective: a playable game in the Tauri window: branded board, animated move scripts, click/drag/keyboard input, HUD, tip-offs, game over detection, reduced motion.
- scope: `src/`, `index.html`, `vite.config.ts` (if needed), `src-tauri/tauri.conf.json` (window title/size, CSP if needed).
- deliverables: brand assets bundled (tokens.css, Bodoni Moda + Inter, 7 gem SVGs); board view; animator for every script step; input controller (click-click, drag, keyboard with focus cursor); HUD (take, job, haul bar, tip-off button); idle tip-off after 16 s honoring settings; play-time tracking reported to the shell; minimal start (new or resume, any phase) and a plain game-over notice (full screens come in Milestone 5); window title `Jewel Thief`; Vitest tests with api mocked from `protocol/fixtures/`.
- depends-on: 3
- definition-of-done:
  ```dod
  # frontend lint
  cmd: pnpm lint
  expect: exit 0
  # frontend typecheck
  cmd: pnpm typecheck
  expect: exit 0
  # frontend format
  cmd: pnpm format:check
  expect: exit 0
  # frontend tests
  cmd: pnpm test
  expect: exit 0
  # frontend build
  cmd: pnpm build
  expect: exit 0
  # rust tests
  cmd: pnpm build >/dev/null && cargo test --workspace
  expect: exit 0
  # window title
  cmd: node -p "require('./src-tauri/tauri.conf.json').app.windows[0].title"
  expect: Jewel Thief
  # play the board
  manual: in `pnpm tauri dev`, swap by click, drag and keyboard; illegal swaps revert; cascades, charged stones and master keys animate in order and the board matches the backend afterwards; HUD take/job/haul update; tip-off button and idle tip-off highlight a move; reduced motion removes travel animation
  ```
- planner-context: |
    Project: Jewel Thief, noir match-3 desktop game (Tauri 2, desktop only, mouse + keyboard).
    Frontend: TypeScript + Vite, no framework, no rendering library; Vitest + jsdom with `src/api.ts`
    mocked (no browser e2e). `src/api.ts` (Milestone 3) is the only door to the backend: commands
    new_game, resume_game, swap → move script + snapshot + highScoreRank, tip_off, idle_hint,
    next_job, snapshot, high_scores, get/set_settings, record_play_time. Snapshot carries board,
    phase (`playing` | `jobComplete` | `gameOver`), seed, job, take, haul, haul target, stats.
    Read `src/api.ts`, the shell protocol and `protocol/fixtures/` first.
    The UI holds no rules: it animates the move script, then renders the snapshot as truth.
    Script steps: swap, revert, clear{cells,cause} (cause match|blast|unlock|keys; one per match
    group, detonation or unlock), detonate{cell}, unlock{cell,color}, create{cell,special},
    fall{moves}, spawn{cells,stones}, score{raw,gain,take,haul,chain} (one per wave, closing it),
    jobComplete, gameOver.
    Rendering: DOM + SVG. 8×8 grid, one element per stone. Gem art = `docs/branding/gems/*.svg`
    (ruby, sapphire, emerald, topaz, amethyst, aquamarine, diamond; each a distinct cut). Charged
    stone and master key need distinct, on-brand visual treatments (charged: the gem with a lit
    inner glow/ring; master key: a colorless, pearl/graphite keyed stone) — design from BRAND.md;
    no glitter, no particles, no space imagery. Board sits in an emerald-cut chamfered frame
    ("jeweller's tray under a single lamp"). Tokens: `docs/branding/tokens.css` (source of truth
    `tokens.json`); fonts in `docs/branding/fonts/` (Bodoni Moda display/narration, Inter for
    HUD with tabular numerals). Copy needed assets into `src/assets/`; do not edit docs/branding.
    CSP is `default-src 'self'; style-src 'self' 'unsafe-inline'` — assets must load under it
    (beware Vite inlining small assets as data: URIs; either disable inlining or extend CSP for
    img-src/font-src data: only).
    Motion (BRAND.md §8): Web Animations API, `--jt-ease-stealth`, nothing bounces; matched stones
    flare once and go dark; specials: detonate = brief 3×3 light flare, unlock = color sweep top
    to bottom. Settings motion = system|reduced|full; reduced (or system +
    prefers-reduced-motion) ⇒ fades and instant moves only. Input is locked while a script plays.
    Input: click stone then adjacent stone; drag a stone toward a neighbor; keyboard: arrows move
    a visible focus cursor, Enter/Space selects, then arrow or Enter on an adjacent cell swaps,
    Escape cancels, H = tip-off. Clicking a non-adjacent stone moves the selection.
    HUD vocabulary (BRAND.md §3.2): Take (score, no currency symbol), Job N, Haul bar (haul/haul
    target from the snapshot), Tip-off button. Tip-off highlights the returned pair. Idle
    tip-off: after 16 s without input, call idle_hint and highlight (only if setting on). Track
    active play time (pause when document hidden) and send via record_play_time periodically and
    on job/game end (the shell accepts it in every phase, including after game over).
    Flow for this milestone: on launch resume_game if available else new_game; a snapshot in
    phase `jobComplete` (from a script step or a resumed save) ⇒ call next_job and continue; on
    gameOver show a plain notice with a "Take a job" button. Full title, narration and stats
    screens are Milestone 5 — keep a screen-switching seam for them.
    Tests: mocked api returns the `protocol/fixtures/` files. For the fixture script containing
    every step kind, the animator must handle each step and the board DOM after playback must
    equal a direct render of the fixture snapshot, in both full and reduced motion.
    Window: title `Jewel Thief`, size suited to the board + HUD (e.g. min ~720×760), productName
    may stay. Gates: pnpm lint/typecheck/format:check/test/build and cargo test --workspace.

## Milestone 5 — Screens, narration and records
- slug: screens-narration
- objective: the full game loop around the board: title screen, job intros and completions with narration, No way in with stats, high scores, settings, continue/resume.
- scope: `src/` (screens, content data, styles, tests); shell/core/fixtures only if a protocol gap is found.
- deliverables: title screen (stacked lockup, rotating lines, Take a job / Continue / High scores / Settings); job intro and job complete screens; hand-written content for jobs 1–12 plus seeded procedural fallback; No way in screen with narration and stats; high-score table; settings screen (motion, idle tip-off); copy validation tests; Vitest tests for every screen transition.
- depends-on: 4
- definition-of-done:
  ```dod
  # frontend lint
  cmd: pnpm lint
  expect: exit 0
  # frontend typecheck
  cmd: pnpm typecheck
  expect: exit 0
  # frontend format
  cmd: pnpm format:check
  expect: exit 0
  # frontend tests
  cmd: pnpm test
  expect: exit 0
  # frontend build
  cmd: pnpm build
  expect: exit 0
  # rust tests
  cmd: pnpm build >/dev/null && cargo test --workspace
  expect: exit 0
  # narration files present
  cmd: [ "$(ls src/content/*.json 2>/dev/null | wc -l)" -ge 1 ] && echo present
  expect: present
  # no exclamation marks in narration
  cmd: grep -rn '!' src/content --include='*.json' | wc -l
  expect: 0
  # game loop
  manual: in `pnpm tauri dev`: title shows lockup and rotating lines; Take a job → job intro → board → job complete narration → next job intro; quit mid-job and relaunch shows Continue and restores the exact board, take and job text; No way in shows narration and stats; high scores list the game; settings persist across relaunch; copy reads in the BRAND.md voice
  ```
- planner-context: |
    Project: Jewel Thief, noir match-3 desktop game. Read `docs/branding/BRAND.md` fully (voice
    §3, vocabulary §3.2, sample copy §3.3, logo §4, type §6, imagery §7, motion §8, content
    boundaries §9, differentiation §10). Frontend: TypeScript + Vite, no framework, Vitest + jsdom
    with `src/api.ts` mocked from `protocol/fixtures/`. Milestone 4 delivered the board, animator,
    input, HUD and a screen-switching seam with a plain game-over notice; read `src/` first.
    Backend (via `src/api.ts` only): new_game, resume_game (none if no save), swap (its result
    carries highScoreRank when the game ends), tip_off, idle_hint, next_job, snapshot (phase
    `playing` | `jobComplete` | `gameOver`, game seed, job, take, haul, haul target, stats incl.
    time played), high_scores (top 10: take, jobs completed, date), get/set_settings (motion
    system|reduced|full, idleTipOff on|off), record_play_time. After game over the shell keeps
    the finished game in memory: snapshot and record_play_time still work. If a needed field is
    missing from the protocol, add it in shell + fixtures + api.ts with tests (core only if it
    truly lacks the data).
    Screens:
    - Title: stacked lockup (`docs/branding/logo/lockup-pearl.svg`), a rotating narration line
      (BRAND.md §3.3 title lines plus a few more in the same voice), buttons: Take a job,
      Continue (only when a save exists), High scores, Settings. Taking a job while a save exists
      asks for confirmation (it overwrites the save).
    - Job intro (before every job incl. job 1 and on Continue): "Job N. <Title>." + intro line.
      Jobs 1–12 hand-written in a content data file under `src/content/` (invented surnames,
      contemporary luxury venues, security details; never real people or brands). Jobs ≥13:
      procedural from word lists, seeded by the snapshot's game seed + job number so text is
      stable on resume.
    - Job complete: a completion line (BRAND.md samples + more), then next_job, then the next job
      intro. Continue on a save in phase `jobComplete` enters here.
    - No way in: narration line, then stats (take, jobs completed, stones taken, longest chain,
      charged stones made, master keys made, time played), then High scores / Take a job / Title.
      Before showing stats, flush play time with record_play_time, then read snapshot.
    - High scores: table of top 10; highlight the row at highScoreRank when arriving from the
      game that just ended.
    - Settings: motion and idle tip-off; plain control language; persisted via set_settings.
    - Occasional big-chain narration (e.g. chain ≥ 4) shown briefly over the board, non-blocking.
    Voice rules: first-person thief, present tense, short sentences, dry; no exclamation marks, no
    emoji, no ALL CAPS except tracked-caps labels; thief never named or gendered. All narration
    lives in JSON files under `src/content/` and nowhere else (DoD checks require at least one
    such file and grep them for "!"). Differentiation: never use another game's announcer words,
    rank/badge names, stat-screen layout, or warp/space transitions.
    Motion: reveals fade up from black; no bounce; honor reduced motion. Gates: pnpm
    lint/typecheck/format:check/test/build and cargo test --workspace.
