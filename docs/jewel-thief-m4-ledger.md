# jewel-thief-m4 — Ledger

Single source of truth for execution state. Sections are owned by different agents —
the planner seeds Plan + Phases; the decomposer fills Steps per phase; the supervisor
updates Steps and appends Revisions.

## Plan
- plan-name: jewel-thief-m4
- current-phase: done
- working-branch: milestone/4-board-ui
- starting-commit: 0430e0a174d5827e93a74351c4d406b2e13b6531
- default-branch: master
- artifacts-dir: docs/

## Phases
| Phase | Status  | Notes |
|------:|---------|-------|
| 1     | complete | Foundation: assets, config, board and HUD views |
| 2     | complete | Play: animator, input, game flow, tip-offs, play clock |

## Steps
| id | phase | status | files | commit | tokens | tool_uses | wall_s | retries |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| p1-01 | 1 | done | .prettierignore, docs/jewel-thief-m4-p1-01-report.md, index.html, src-tauri/tauri.conf.json, src/assets/fonts/BodoniModa-Italic[opsz, wght].ttf, src/assets/fonts/BodoniModa-OFL.txt, src/assets/fonts/BodoniModa[opsz, wght].ttf, src/assets/fonts/Inter-OFL.txt, src/assets/fonts/Inter[opsz, wght].ttf, src/assets/gems/amethyst.svg, src/assets/gems/aquamarine.svg, src/assets/gems/diamond.svg, src/assets/gems/emerald.svg, src/assets/gems/ruby.svg, src/assets/gems/sapphire.svg, src/assets/gems/topaz.svg, src/assets/tokens.css, src/vite-env.d.ts, vite.config.ts | 3854a07ca612 | 18957 | 8 | 27 | 0 |
| p1-02 | 1 | done | docs/jewel-thief-m4-p1-02-report.md, src/assets/master-key.svg | 8051536d5c6a | 22063 | 5 | 27 | 0 |
| p1-03 | 1 | done | docs/jewel-thief-m4-p1-03-report.md, src/motion.test.ts, src/motion.ts | 49b25aed4a11 | 15821 | 7 | 28 | 0 |
| p1-04 | 1 | done | docs/jewel-thief-m4-p1-04-report.md, src/test-support/ipc.ts, src/test-support/match-media.ts, src/test-support/support.test.ts, src/test-support/waapi.ts | 91382e90865f | 17780 | 5 | 33 | 0 |
| p1-05 | 1 | done | docs/jewel-thief-m4-p1-05-report.md, src/hud.test.ts, src/hud.ts | 7d05ffd32da7 | 16975 | 6 | 26 | 0 |
| p1-06 | 1 | done | docs/jewel-thief-m4-p1-06-report.md, src/styles.css | 598ccbe88623 | 20463 | 7 | 35 | 0 |
| p1-07 | 1 | done | docs/jewel-thief-m4-p1-07-report.md, src/board.test.ts, src/board.ts | 6fc7e2ee266a | 21488 | 5 | 43 | 0 |
| p1-08 | 1 | done | docs/jewel-thief-m4-p1-08-report.md, src/app.test.ts, src/app.ts, src/main.ts | b12150d56786 | 16791 | 6 | 27 | 0 |
| p2-01 | 2 | done | docs/jewel-thief-m4-p2-01-report.md, src/animator.test.ts, src/animator.ts | e3085f17857a | 22583 | 5 | 42 | 0 |
| p2-02 | 2 | done | docs/jewel-thief-m4-p2-02-report.md, src/input.test.ts, src/input.ts | 51a8a9793de0 | 20161 | 6 | 40 | 0 |
| p2-03 | 2 | done | docs/jewel-thief-m4-p2-03-report.md, src/idle.test.ts, src/idle.ts, src/play-clock.test.ts, src/play-clock.ts | 24a410ddde60 | 16810 | 5 | 29 | 0 |
| p2-04 | 2 | done | docs/jewel-thief-m4-p2-04-report.md, src/game-over.test.ts, src/game-over.ts, src/screens.test.ts, src/screens.ts, src/styles.css | db742404ec23 | 16768 | 5 | 26 | 0 |
| p2-05 | 2 | done | docs/jewel-thief-m4-p2-05-report.md, src/app.test.ts, src/app.ts | 020b811c6258 | 22788 | 6 | 39 | 0 |
| p2-06 | 2 | done | docs/jewel-thief-m4-p2-06-report.md, src/app-play.test.ts | e86919599f68 | 19273 | 6 | 32 | 0 |

### Phase 1 notes
- Graph: wave 1 = p1-01, p1-02, p1-03, p1-04, p1-05, p1-06 (parallel, disjoint scopes). wave 2 = p1-07 (depends p1-01 gems + vite-env.d.ts, p1-02 master-key.svg). wave 3 = p1-08 (depends p1-01, p1-04, p1-05, p1-07); p1-08 is the integration gate (full lint/typecheck/format/test/build + asset-emission checks).
- Bootstrap (run in every worktree before launch): `pnpm install --frozen-lockfile`. (Rust DoD item additionally needs `pnpm build` before cargo; no phase-1 step runs cargo.)
- Tiers/routes: p1-01 lite (apply block + exact cp commands); all others standard, mechanical. p1-02 (master-key art) and p1-06 (styles) carry brand design; their acceptance checks structure/palette only — the "brand look" manual DoD item is the real check.
- Couplings:
  - p1-01 creates src/assets/ (copies) and p1-02 creates src/assets/master-key.svg: disjoint files, same directory.
  - p1-06 styles.css is written against the DOM contracts pinned in p1-05 (HUD classes) and p1-07 (board/overlay classes) and the app layout `#app > section.jt-game > header.jt-hud, div.jt-frame.jt-chamfer` from p1-08. Any rename in those steps breaks styling silently.
  - p1-03 motion.test.ts stubs WAAPI/matchMedia inline (kept parallel to p1-04); phase 2 tests should use src/test-support/ helpers.
  - tauri.conf.json change (p1-01) is validated only by the phase DoD's cargo test run.
- Contracts for phase 2:
  - src/board.ts exports: mountBoard(parent) -> .jt-frame, unmountBoard, boardElement() -> .jt-board|null, stoneElement(stone, cell), renderBoard(board), stoneAt(cell), moveStone(el, to), createStone(stone, cell), removeStone(el), showSelection(cell|null), showCursor(cell|null), showHint(a, b), clearHint(), flare(cells) -> HTMLElement[] (.jt-flare in overlay; caller animates/removes), clearOverlay(). Module-level singleton state. Overlay elements: div.jt-selection|jt-cursor|jt-hint|jt-flare with data-col/data-row, inline --col/--row, aria-hidden. Stone glow color via CSS var --glow per data-color (set in styles.css).
  - src/motion.ts exports: MotionMode, DURATION {quick 120, base 240, slow 480}, EASE_STEALTH, EASE_REVEAL, resolveMotion(setting), play(el, keyframes, options) (default easing EASE_STEALTH).
  - src/hud.ts exports: HudValues, createHud(values) -> header.jt-hud, updateHud(hud, Partial<HudValues>) (score steps pass {take, haul}), setTipOffEnabled(hud, enabled). Tip-off button `button[data-action="tip-off"]` has no listener yet.
  - src/test-support/: ipc.ts (fixtures, fixtureFor, IpcCall, IpcOverrides, installIpc(overrides) -> calls[], resetIpc), waapi.ts (AnimateCall, stubAnimate() -> {calls, restore}, animatedProperties(calls), easingsUsed(calls)), match-media.ts (stubMatchMedia(reduce) -> restore).
  - src/app.ts exports: LaunchResult, renderGame(root, snapshot), launch(root) -> {settings, snapshot}|null (static; no game-over notice, no input). Phase 2 game controller/screen seam replaces or wraps it; src/main.ts imports ./assets/tokens.css then calls launch(#app).
  - src/styles.css: no @keyframes/animation/transition on stone transform; phase 2 may add notice/screen styles to it.

### Phase 2 notes
- Graph: wave 1 = p2-01 (animator), p2-02 (input), p2-03 (play clock + idle timer), p2-04 (screens seam + game-over notice + styles) — parallel, disjoint scopes, all built only on phase-1 modules. wave 2 = p2-05 (controller rewrite of src/app.ts + src/app.test.ts; depends p2-01..p2-04). wave 3 = p2-06 (integration tests src/app-play.test.ts; may minimally fix src/app.ts; depends p2-05) — integration gate (lint/typecheck/format/test/build + importer/data-URI/greet checks). Rust DoD item left to the supervisor's dod-run.
- Bootstrap (every worktree): `pnpm install --frozen-lockfile`.
- Routes/tiers: all mechanical, standard. Brand look/motion feel is covered by the manual DoD items only.
- Required-tests mapping: (1) fixture playback -> src/animator.test.ts (p2-01; imports '../protocol/fixtures/script.json' literally for the DoD grep); (2) input via api.swap -> src/app-play.test.ts (p2-06), unit-level in src/input.test.ts (p2-02); (3) flow, (4) HUD, (5) tip-off button + H -> src/app.test.ts (p2-05); (6) idle, (7) play clock -> src/app-play.test.ts (p2-06), unit-level in src/idle.test.ts / src/play-clock.test.ts (p2-03).
- Couplings: p2-05 is specified against the exact exports pinned in p2-01..p2-04 step contexts; renaming any breaks p2-05. src/main.ts unchanged (still `void launch(root)`; launch now returns Promise<void>). p2-04 adds `overflow: hidden` to `.jt-board` (spawn travel clipping). p2-06 shares src/app.ts with p2-05 (sequential, no conflict).
- Contracts for Milestone 5:
  - src/screens.ts: Screen = { mount(root, params: unknown); unmount() }, setScreenRoot, registerScreen(name: string, screen), showScreen(name, params?), currentScreen(), resetScreens(). M4 screens: 'game', 'gameOver' (registered in launch).
  - src/app.ts: launch(root), applySettings(settings), requestSwap(a, b), requestTipOff(), settled(), shutdown(), currentSnapshot(). Game-over notice receives { take, highScoreRank, onTakeAJob } (src/game-over.ts GameOverParams).
  - src/input.ts: attachInput(board, { isLocked, onSwap, onTipOff, onActivity }) -> { detach, clearSelection }; DRAG_THRESHOLD_PX 16.
  - src/play-clock.ts: createPlayClock(send, now?) -> { setPlaying, flush, dispose }, FLUSH_INTERVAL_MS 30000. src/idle.ts: createIdleTimer(onIdle, delayMs?) -> { arm, stop }, IDLE_TIP_OFF_MS 16000.
  - src/animator.ts: playScript(script, { motion, onStep?, onScore? }), PlayOptions, ScoreStep.
- Manual DoD item `play the board` (human answer, relayed 2026-12-06 via the lead developer, verbatim): "Everything works, except that i wasn't able to check reduced motion. Let's continue anyway."
  - Confirmed by the user: click, drag and keyboard swaps, illegal-swap revert, cascades, charged stones, master keys, HUD updates, tip-off button, idle tip-off.
  - NOT verified: "reduced motion removes travel animation". The user explicitly decided to proceed with it unverified; the project-level DoD has a later manual item covering reduced motion, and Milestone 5 adds the settings screen that makes it easy to test.

## Revisions
| phase | failed step | revision note | outcome |
| --- | --- | --- | --- |
