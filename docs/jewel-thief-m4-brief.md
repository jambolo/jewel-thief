# jewel-thief-m4 — Brief

## Goal
Milestone 4 "Playable board UI": a playable game in the Tauri window — branded board, animated move scripts, click/drag/keyboard input, HUD (Take, Job, Haul bar, Tip-off button), tip-offs (button, `H`, idle after 16 s), game-over detection with a plain notice, play-time reporting, reduced motion, window title `Jewel Thief`. Full title/narration/stats/settings screens are Milestone 5; this milestone leaves a screen-switching seam for them.

## Context

### Project
- Jewel Thief: noir match-3 desktop game. Tauri 2, desktop only, mouse + keyboard, single local player.
- Repo root: `/home/john/projects/jewel-thief`. Working branch `milestone/4-board-ui`. Facts below read at commit `0430e0a174d5827e93a74351c4d406b2e13b6531`; edits shift them — re-verify against live source.
- Layout:
  - `src-core/` — crate `jewel-thief-core`: ALL game rules. Not touched this milestone.
  - `src-tauri/` — crate `jewel-thief`: thin Tauri shell, persistence. Only `src-tauri/tauri.conf.json` is touched this milestone.
  - `src/` — TypeScript UI (Vite, no framework, no rendering library). Current files: `src/api.ts`, `src/api.test.ts`, `src/main.ts` (2-line placeholder: comment + `export {};`), `src/styles.css` (24-line template styles; replace freely).
  - `protocol/fixtures/` — golden JSON for the shell protocol, shared by Rust and Vitest tests. READ-ONLY this milestone (Rust tests in `src-tauri/src/protocol.rs` and `src-tauri/src/lib.rs` pin them byte-for-value).
  - `docs/branding/` — brand source of truth. READ-ONLY. `BRAND.md`, `tokens.css`, `tokens.json`, `fonts/`, `gems/`, `logo/`.
- `index.html` (repo root): `<title>jewel-thief</title>`, `<link rel="stylesheet" href="/src/styles.css" />`, `<main id="app"><h1>jewel-thief</h1></main>`, `<script type="module" src="/src/main.ts"></script>`.

### Commands (run from repo root; pnpm 12, node 26)
| Purpose | Command |
| --- | --- |
| lint | `pnpm lint` (= `eslint .`; config `eslint.config.mjs`: `@eslint/js` recommended + `typescript-eslint` recommended; ignores `dist/ coverage/ target/`) |
| typecheck | `pnpm typecheck` (= `tsc --noEmit`; `tsconfig.json` includes `src`, `strict`, `noUnusedLocals`, `noUnusedParameters`, `noImplicitReturns`, `"types": []`, lib ES2022+DOM+DOM.Iterable) |
| format check | `pnpm format:check` (= `prettier --check .`) |
| format files | `pnpm exec prettier --write <explicit src/ paths>` — never `pnpm format`, never on `docs/` |
| tests | `pnpm test` (= `vitest run`; jsdom; include `src/**/*.test.ts`) |
| single test file | `pnpm exec vitest run src/<file>.test.ts` |
| build | `pnpm build` (= `tsc --noEmit && vite build`, output `dist/`, gitignored) |
| rust tests | `pnpm build >/dev/null && cargo test --workspace` (`pnpm build` must precede any cargo command that compiles `src-tauri`; it embeds `dist/`) |
| run app | `pnpm tauri dev` (manual only) |

- Prettier config `.prettierrc.json`: `semi: true`, `singleQuote: true` (applies to CSS too), `trailingComma: "all"`, `printWidth: 132`, `endOfLine: "auto"`.
- `.prettierignore` currently lists: `pnpm-lock.yaml node_modules dist/ coverage/ target/ src-tauri/gen/ src-tauri/icons/ *.md *.yaml *.yml docs/jewel-thief-*.md docs/PLAN.md docs/branding/ docs/sources/`.
- `vite.config.ts` (imports `defineConfig` from `vitest/config`): `clearScreen: false`, `server { port: 5173, strictPort: true }`, `build { outDir: 'dist', target: 'esnext', emptyOutDir: true }`, `test { environment: 'jsdom', include: ['src/**/*.test.ts'] }`.
- `node_modules/vite/client.d.ts` declares modules `*.css`, `*.svg`, `*.ttf` (default export = URL string). It is NOT loaded today (`"types": []`).

### Window / CSP (`src-tauri/tauri.conf.json`)
- `app.windows[0]`: `label "main"`, `title "jewel-thief"`, `width 800`, `height 600`, `resizable true`. `productName` is `"jewel-thief"` (may stay).
- `app.security.csp`: `default-src 'self'; style-src 'self' 'unsafe-inline'`. No `img-src`/`font-src` → both fall back to `'self'`; `data:` URIs are BLOCKED.
- Verified at planning: with default Vite settings, `emerald.svg` (3132 B) and `aquamarine.svg` (3458 B) are under Vite's 4096-B `assetsInlineLimit` and get inlined as `data:image/svg+xml,...` (CSP violation). Font files and bracketed names (`Inter[opsz,wght].ttf`) build fine (emitted as `Inter_opsz_wght_-<hash>.ttf`).

### API (`src/api.ts`, Milestone 3) — the only door to the backend
- Only `src/api.ts` imports `@tauri-apps/api`. Every other module imports `api` and types from `./api`.
- Types (exact):
  - `Color = 'ruby'|'sapphire'|'emerald'|'topaz'|'amethyst'|'aquamarine'|'diamond'`
  - `Stone = { color: Color; kind: 'plain' | 'charged' } | { kind: 'masterKey' }`
  - `Cell = { col: number; row: number }`; `Board = { rows: (Stone | null)[][] }` — `rows[row][col]`, 8×8, row 0 = TOP, gravity pulls toward row 7.
  - `Phase = 'playing' | 'jobComplete' | 'gameOver'`
  - `Stats = { moves, take, jobsCompleted, stonesTaken, longestChain, chargedMade, keysMade, timePlayedMs }` (numbers)
  - `Snapshot = { board, phase, seed, job, take, haul, haulTarget, stats }`
  - `ClearCause = 'match'|'blast'|'unlock'|'keys'`; `FallMove = { from: Cell; to: Cell }`
  - `Step` (discriminated by `kind`): `swap{a,b}`, `revert{a,b}`, `clear{cause,cells}`, `detonate{cell}`, `unlock{cell,color}`, `create{cell,special: Stone}`, `fall{moves: FallMove[]}`, `spawn{cells: Cell[], colors: Color[]}` (colors[i] is the plain stone spawned at cells[i]; NOTE field is `colors`, not `stones`), `score{raw,gain,take,haul,chain}`, `jobComplete`, `gameOver`.
  - `Wave = { chain: number; steps: Step[] }`; `MoveScript = { lead: Step[]; waves: Wave[]; tail: Step[]; snapshot: Snapshot }`
  - `SwapResult = { script: MoveScript; highScoreRank: number | null }`; `TipOffResult = { a: Cell; b: Cell; cost: number; snapshot: Snapshot }`; `Hint = { a: Cell; b: Cell }`
  - `Motion = 'system'|'reduced'|'full'`; `IdleTipOff = 'on'|'off'`; `Settings = { motion: Motion; idleTipOff: IdleTipOff }`; `ScoreEntry = { take; jobsCompleted; date: string }`
- `api` methods: `newGame(): Promise<Snapshot>`, `resumeGame(): Promise<Snapshot|null>`, `swap(a,b): Promise<SwapResult>`, `tipOff(): Promise<TipOffResult>`, `idleHint(): Promise<Hint|null>`, `nextJob(): Promise<Snapshot>`, `snapshot(): Promise<Snapshot|null>`, `highScores(): Promise<ScoreEntry[]>`, `getSettings(): Promise<Settings>`, `setSettings(s): Promise<Settings>`, `recordPlayTime(seconds: number): Promise<Snapshot|null>`.
- Shell semantics: `swap`/`tip_off` valid only in `playing`; `next_job` only in `jobComplete`; otherwise the promise rejects with a string. `resume_game` returns null when no save exists (a finished game deletes the save). `idle_hint` returns null outside `playing`. `record_play_time(seconds)` takes an unsigned INTEGER (Rust `u64`; send whole seconds only), adds to `stats.timePlayedMs`, works in every phase including after game over. `tip_off` deducts its cost from take and haul (in the returned snapshot). The command reaching `gameOver` inserts the high score and returns `highScoreRank` (0-based or null).
- Script order produced by the core (real games): `lead` = `[swap]` (legal) or `[swap, revert]` (illegal). Each wave: `clear(match)` per group, then per detonation `detonate` + `clear(blast)`, then `create`s, then `fall`, `spawn`, `score` (last). Master-key-vs-color wave: `unlock`, `clear(unlock)` (+ detonations), fall, spawn, score. Key-vs-key wave: `clear(keys)`, fall, spawn, score. `tail` holds `jobComplete` or `gameOver` when reached. A `create` cell was NOT cleared — the special replaces the stone in place.

### Fixtures (`protocol/fixtures/`)
- `commands.json`: array of `{ name, args, result }` for the 11 commands; result file per command: `new_game`→`snapshot-playing.json`, `resume_game`→`snapshot-job-complete.json`, `swap`→`swap-result.json`, `tip_off`→`tip-off-result.json`, `idle_hint`→`hint.json`, `next_job`→`snapshot-playing.json`, `snapshot`→`snapshot-game-over.json`, `high_scores`→`scores.json`, `get_settings`/`set_settings`→`settings.json`, `record_play_time`→`snapshot-game-over.json`.
- `script.json` (a `MoveScript`): lead `[swap (2,3)-(3,3), revert (2,3)-(3,3)]`; wave chain 1: `clear/match [(2,3),(3,3),(4,3)]`, `detonate (0,0)`, `unlock (1,0) sapphire`, `create (4,3) {emerald, charged}`, `fall [(4,2)->(4,3)]`, `spawn [(4,0)] [topaz]`, `score {raw 300, gain 300, take 4200, haul 1500, chain 1}`; wave chain 2: `clear/keys [(5,5)]`, `score {raw 100, gain 200, take 4400, haul 1700, chain 2}`; tail `[jobComplete, gameOver]`; snapshot phase `playing`. It contains all 11 step kinds. It is SYNTHETIC: steps are not consistent with any board (e.g. `fall` lands on the cell `create` just filled). `script.snapshot.board` equals `snapshot-playing.json`'s board.
- `swap-result.json`: same lead/waves, tail `[gameOver]`, snapshot phase `gameOver`, `highScoreRank: 2`.
- `snapshot-playing.json` / `snapshot-job-complete.json` / `snapshot-game-over.json`: same board, phases `playing`/`jobComplete`/`gameOver`; job 3, take 4200, haul 1500, haulTarget 2000. Board is full; (0,0) = `{ruby, charged}`, (1,0) = `{masterKey}`, rest plain.
- `tip-off-result.json`: a (2,3), b (3,3), cost 500, snapshot phase `playing`. `hint.json`: a (2,3), b (3,3). `settings.json`: `{ motion: 'reduced', idleTipOff: 'off' }`.
- Existing mocking pattern (`src/api.test.ts`): `import { mockIPC, clearMocks } from '@tauri-apps/api/mocks'`; JSON imported directly (`import script from '../protocol/fixtures/script.json'`); `mockIPC((cmd, args) => fixtureFor(cmd))`; `afterEach(() => clearMocks())`.

### jsdom facts (vitest environment)
- `Element.prototype.animate` is NOT implemented. `window.matchMedia` is not reliably present. `PointerEvent` exists. Layout is zero (`getBoundingClientRect` → 0s). `document.visibilityState` is `'visible'` and can be overridden with `Object.defineProperty(document, 'visibilityState', { value: 'hidden', configurable: true })` + dispatching `visibilitychange`.

### Brand (from `docs/branding/BRAND.md`, `docs/branding/tokens.css`)
- Vocabulary (§3.2): score = **Take** (plain number, no currency symbol); level = **Job** (`Job 3`); progress bar = **Haul**; hint = **Tip-off**; game over = **No way in**; cascade = **Chain**; Power Gem = **Charged stone**; Hypercube = **Master key**; new game = **Take a job**. UI controls use plain language; no exclamation marks, no emoji.
- Color (§5): world is black; ONLY gems carry saturated color; chrome is monochrome. Neutrals tokens `--jt-ink #0b0b0d` (bg), `--jt-onyx` (panels), `--jt-graphite` (raised/borders), `--jt-slate`, `--jt-smoke` (muted text), `--jt-platinum` (secondary text), `--jt-pearl #ece8e1` (primary text, focus ring). Semantic aliases `--jt-bg --jt-surface --jt-surface-raised --jt-border --jt-border-strong --jt-text --jt-text-secondary --jt-text-muted --jt-focus`. Gem colors `--jt-<color>`; glows `--jt-glow-<color>` (rgb with alpha). Gems cast light: when matched or selected a gem spills its glow onto the surrounding board.
- Gem art `docs/branding/gems/<color>.svg` (viewBox 0 0 100 100, each a distinct cut: ruby heart, sapphire cushion, emerald octagon, topaz pear, amethyst marquise, aquamarine trillion, diamond round brilliant). Step-cut facets, lit from top left, one small four-point glint. Distinct silhouettes are an accessibility requirement.
- Typography (§6): Bodoni Moda (display/narration; weight 500 display, italic 400 narration; hairlines vanish below 18 px) and Inter (UI/HUD/numbers, 400/500, `font-feature-settings: "tnum"` for numbers). Labels: Inter caps tracked `--jt-tracking-label` (0.16em) 12–13 px. Fonts: `--jt-font-display`, `--jt-font-ui`. Max two weights per screen.
- `tokens.css` defines three `@font-face` rules with `src: url("fonts/<file>.ttf")` (relative), `:root` tokens, `.jt-chamfer` (emerald-cut clip-path using `--jt-chamfer: 10px`), and `@media (prefers-reduced-motion: reduce)` zeroing `--jt-dur-*`. Motion tokens: `--jt-ease-stealth: cubic-bezier(0.2, 0, 0, 1)`, `--jt-ease-reveal: cubic-bezier(0.4, 0, 0.2, 1)`, `--jt-dur-quick 120ms`, `--jt-dur-base 240ms`, `--jt-dur-slow 480ms`. Also `--jt-shadow`, `--jt-vignette`, `--jt-space-*`, `--jt-text-*`, `--jt-radius 2px`, `--jt-hairline 1px`.
- Font files in `docs/branding/fonts/`: `BodoniModa[opsz,wght].ttf`, `BodoniModa-Italic[opsz,wght].ttf`, `Inter[opsz,wght].ttf`, `BodoniModa-OFL.txt`, `Inter-OFL.txt`.
- Imagery (§7): board sits in an emerald-cut chamfered frame on a dark surface, "a jeweller's tray under a single lamp"; subtle grain/vignette allowed; no lens flares, sparkles, confetti.
- Motion (§8): things slip into place and never bounce; `--jt-ease-stealth`; reveals fade up from black; matched gems flare once and go dark, never pop or explode into particles; respect `prefers-reduced-motion`.
- Differentiation (§10): no cosmic, mystical or space imagery; no glossy candy gems — stones are dark, faceted, lit from one side.

### Design decisions (fixed by this brief)
- Assets: copy, byte-identical, `docs/branding/tokens.css` → `src/assets/tokens.css`; every file of `docs/branding/fonts/` → `src/assets/fonts/` (keep names, licenses included); every file of `docs/branding/gems/` → `src/assets/gems/`. Copies are never edited or reformatted; `.prettierignore` gains the line `src/assets/` (tokens.css copy uses double quotes and fails `prettier --check` under `singleQuote`). The app imports `./assets/tokens.css` from TS (Vite resolves the font urls).
- CSP stays exactly `default-src 'self'; style-src 'self' 'unsafe-inline'`. `vite.config.ts` sets `build.assetsInlineLimit: 0` so no asset becomes a `data:` URI.
- Type support: new `src/vite-env.d.ts` containing `/// <reference types="vite/client" />` (makes `.svg`/`.css`/`.ttf` imports typecheck despite `"types": []`).
- Gems render as `<img class="jt-gem" src="<imported svg URL>" alt="" draggable="false">` inside each stone element (URL imports, not inline SVG — the gem SVGs reuse gradient ids).
- Charged stone: the gem image plus a lit inner glow/ring treatment in that gem's `--jt-glow-<color>` and a pearl hairline ring; static (no looping animation). Master key: new authored asset `src/assets/master-key.svg` (viewBox 0 0 100 100, same step-cut facet language as the gems, colorless graphite body with pearl rim, an engraved keyhole motif, lit top left with one small four-point glint; no color fill outside the neutral palette). Both must read as distinct from every plain gem including diamond.
- Board DOM contract (tests and later modules rely on it):
  - `.jt-frame` (chamfered emerald-cut frame, class `jt-chamfer` or equivalent clip-path) contains `.jt-board`.
  - `.jt-board` (`tabindex="0"`, `aria-label="Board"`) contains exactly two layers: `.jt-stones` then `.jt-overlay`.
  - `.jt-stones` holds exactly one `.jt-stone` element per non-null cell and nothing else. A freshly rendered stone element is exactly: `class="jt-stone"`, `data-col`, `data-row`, `data-kind` (`plain`|`charged`|`masterKey`), `data-color` (omitted for master key), `role="img"`, `aria-label` (`Ruby`, `Charged ruby`, `Master key`, …), inline style setting only `--col: <c>; --row: <r>`, and its child `img.jt-gem` (plus, for charged, the ring/glow child). Stones are ordered row-major (row 0 col 0 first). Rendering the same board twice yields identical `innerHTML`.
  - Position: CSS places a stone via `transform` computed from `--col`/`--row` and a `--cell` size custom property; each stone box is exactly one cell. Layout must never be measured in JS.
  - Selection, focus cursor, hint highlight, detonation flares live as elements in `.jt-overlay`, never as classes/attributes on `.jt-stone` elements.
- Board view API (`renderBoard` name fixed — a DoD check greps for it; other names indicative): `renderBoard(board)` replaces `.jt-stones` children from a `Board`; `stoneAt(cell)` returns the element at a cell or null; `moveStone(el, to)` updates `data-col`/`data-row`/`--col`/`--row`; `createStone(stone, cell)`; `removeStone(el)`; overlay helpers `showSelection(cell|null)`, `showCursor(cell|null)`, `showHint(a, b)` / `clearHint()`, `flare(cells)`.
- Motion module: `resolveMotion(setting: Motion): 'full' | 'reduced'` — `reduced` → reduced; `full` → full; `system` → reduced iff `window.matchMedia?.('(prefers-reduced-motion: reduce)').matches`, else full (missing `matchMedia` ⇒ full). One wrapper `play(el, keyframes, options): Promise<void>` around `el.animate(...)` that awaits `.finished`, resolves immediately when `el.animate` is not a function (jsdom), and swallows `AbortError` from cancellation. ALL animation goes through this wrapper. JS constants mirror tokens: durations 120/240/480 ms, easings `'cubic-bezier(0.2, 0, 0, 1)'` (stealth, default for all travel) and `'cubic-bezier(0.4, 0, 0.2, 1)'` (reveal); no other easing strings anywhere (both curves have no overshoot ⇒ nothing bounces). Durations come from these JS constants, not from CSS variables (tokens.css zeroes `--jt-dur-*` under OS reduced motion, which must not override an explicit `full` setting).
- Animator (exported name `playScript` is fixed; a DoD check greps for it): `playScript(script: MoveScript, opts: { motion: 'full' | 'reduced'; onStep?: (step: Step) => void; onScore?: (step) => void })` plays `lead`, then each wave's steps, then `tail`, strictly in order, awaiting each step; calls `onStep` before every step; at the end calls `renderBoard(script.snapshot.board)` (the snapshot is truth). Per step:
  - `swap`/`revert`: the two stones exchange cells (full: travel; reduced: instant).
  - `clear`: matched stones flare once (glow in their color) and go dark (opacity → 0), then are removed. `cause: 'unlock'` sweeps top to bottom (stagger by row). Reduced: fade out only.
  - `detonate`: a brief light flare over the 3×3 around the cell (clamped to the board) in the overlay layer. Reduced: short opacity fade only.
  - `unlock`: the key at `cell` flares in `color`'s glow. Reduced: fade.
  - `create`: the stone at `cell` (if any) is replaced by the special (crossfade). Reduced: fade.
  - `fall`: each stone moves `from`→`to` (full: travel; reduced: instant).
  - `spawn`: new plain stones (`colors[i]` at `cells[i]`) enter from above the board (full: travel from above + fade; reduced: fade in).
  - `score`: invokes `onScore(step)` so the HUD shows `take`/`haul` mid-script; no board change.
  - `jobComplete`, `gameOver`: no board animation; the controller acts on `script.snapshot.phase`, never on these steps.
  - Tolerance: a step naming a cell with no element, or moving onto an occupied cell, never throws — a missing element is skipped; an occupant at a destination is removed first.
  - Travel uses the individual CSS `translate` property in keyframes with percentages of the stone's own box (one cell = 100%), FLIP style: set the new `--col/--row` first, then animate `translate` from the old offset to `0 0`. No layout measurement. Reduced motion: NO keyframe contains `translate` or `transform` (opacity/filter only); moves are instant.
- Input controller (input is ignored while locked: a script is playing or an api call is pending, or phase ≠ `playing`):
  - Click: click a stone → select; click an orthogonally adjacent stone → swap(selected, it); click a non-adjacent stone → selection moves there; click the selected stone → deselect.
  - Drag: `pointerdown` on a stone, then `pointermove` whose dominant-axis delta from the down point reaches 16 px → swap with the neighbor in that direction (once per gesture; off-board neighbor ⇒ nothing). `pointerup` below threshold behaves as a click. Call `setPointerCapture` only if it exists. Read `clientX/clientY` only.
  - Keyboard on focused `.jt-board`: a visible focus cursor (pearl focus ring, starts at (0,0) or last position) shown once the board has keyboard focus. Arrows move the cursor (clamped at edges) when nothing is selected. Enter/Space: nothing selected ⇒ select cursor cell; cursor on selected ⇒ deselect; cursor adjacent to selected ⇒ swap; non-adjacent ⇒ selection moves to cursor. With a selection, an arrow swaps the selected stone with its neighbor in that direction (edge ⇒ nothing). Escape cancels selection. `h`/`H` (handled at document level while the game screen is shown) = tip-off. `preventDefault` on handled keys.
  - Any input clears the hint highlight and resets the idle timer.
- Game controller / flow:
  - Launch: `getSettings()`; `resumeGame()`; null ⇒ `newGame()`. Then `enterSnapshot(snap)`: `playing` ⇒ show game screen; `jobComplete` ⇒ `nextJob()` then show; `gameOver` ⇒ show game-over notice.
  - Swap: lock input → `api.swap(a,b)` → `playScript` → render snapshot + HUD from `script.snapshot` → `jobComplete` ⇒ flush play time then `nextJob()` and render; `gameOver` ⇒ stop play clock, flush play time, show notice (keep `highScoreRank` and pass it to the notice seam; M4 need not display it) → unlock.
  - Tip-off (button or `H`): only in `playing` and unlocked; `api.tipOff()` → HUD from `result.snapshot` → `showHint(a, b)`.
  - Idle tip-off: `IDLE_TIP_OFF_MS = 16000` after the last input (pointerdown/keydown anywhere, or a completed move); fires only if `settings.idleTipOff === 'on'`, phase `playing`, unlocked, document visible; calls `api.idleHint()` and highlights the pair if non-null; fires once, re-armed by the next input.
  - Any rejected api call: `console.error`, then `api.snapshot()` and render it if non-null; unlock.
  - Play clock: accumulates active ms while `document.visibilityState === 'visible'` AND current phase is `playing` (animation time counts). Flushes whole seconds via `api.recordPlayTime(seconds)` (remainder ms carried, never sends 0) every 30 s of wall time, on `visibilitychange` → hidden, before `nextJob()` on job completion, and on game over. Return value of `recordPlayTime` is ignored. Injectable clock/timers for tests.
  - Screen seam: a small registry `showScreen(name, params)` with M4 screens `game` and `gameOver`; each screen mounts into `#app` and unmounts cleanly. M5 adds `title`, `jobIntro`, `jobComplete`, `noWayIn`, `highScores`, `settings` through the same seam. Game-over notice (plain): heading `No way in`, the final Take, a button `Take a job` ⇒ `newGame()` ⇒ game screen.
- HUD (pure view, updated from snapshot or `score` steps): `[data-hud="take"]` text = take formatted with `toLocaleString('en-US')` (e.g. `4,200`) under label `Take`; `[data-hud="job"]` text `Job <n>`; `[data-hud="haul"]` element with `role="progressbar"`, `aria-valuemin="0"`, `aria-valuenow=<haul>`, `aria-valuemax=<haulTarget>`, fill width `min(1, haul/haulTarget)` (as `--fill` custom property), and `[data-hud="haul-text"]` text `<haul> / <haulTarget>` (both en-US formatted, e.g. `1,500 / 2,000`); `button[data-action="tip-off"]` text `Tip-off`, disabled while locked or phase ≠ `playing`. HUD numbers use Inter with tabular numerals.
- Window: `title "Jewel Thief"`, `width 760`, `height 820`, `minWidth 720`, `minHeight 760`, `resizable true`. `index.html` `<title>Jewel Thief</title>`; remove the placeholder `<h1>`. Board + HUD fit without scrolling at 720×760 and scale with the window (cell size from viewport units via `min()`).
- Required tests (beyond unit tests per module): (1) fixture playback — for each of `full` and `reduced`: render `snapshot-playing.json`'s board, stub WAAPI, `playScript(script.json)`; `onStep` saw all 11 step kinds; `.jt-stones` `innerHTML` equals that of a fresh `renderBoard(script.snapshot.board)`; reduced recorded no keyframe with `translate`/`transform`; full recorded at least one; every recorded `easing` is one of the two token curves. (2) input — click-click, drag past 16 px, keyboard select+arrow each call `api.swap` with the right cells; input during playback is ignored; Escape cancels. (3) flow — launch with resume → `jobComplete` fixture calls `next_job`; resume null → `new_game`; swap result reaching `gameOver` shows `No way in` and `Take a job` restarts via `new_game`. (4) HUD values from `snapshot-playing.json` (`4,200`, `Job 3`, `1,500 / 2,000`). (5) tip-off button and `H` call `tip_off` and highlight (2,3)/(3,3). (6) idle tip-off fires `idle_hint` after 16000 ms only when `idleTipOff: 'on'`, not before, and not when `off`. (7) play clock sends integer seconds, pauses while hidden, flushes on game over.
- Shared test helpers (fixture map, mockIPC installer, WAAPI stub, `matchMedia` stub) live in `src/test-support/` (non-test `.ts` files, imported only by `*.test.ts`; may import `@tauri-apps/api/mocks`).
- Tests: Vitest + jsdom; backend mocked ONLY via `mockIPC` from `@tauri-apps/api/mocks` returning the `protocol/fixtures/` files per `commands.json` (per-test overrides allowed, e.g. settings with `idleTipOff: 'on'`); `clearMocks()` after each test. WAAPI is stubbed in tests by assigning `Element.prototype.animate` a fake that records `(keyframes, options)` and returns `{ finished: Promise.resolve(), cancel() {} }`; restore after. Timers via `vi.useFakeTimers()`.

## Constraints
- Stack: TypeScript + Vite, no frontend framework, no rendering/animation library, no new runtime dependencies. DOM + SVG + CSS custom properties; animation only via the Web Animations API through the motion wrapper.
- The UI holds no game rules: never computes matches, legality, gravity or scores. It animates the script, then renders `script.snapshot` as truth. An illegal swap is shown only because the script contains `revert`.
- `src/api.ts` stays the only importer of `@tauri-apps/api` in non-test code; its exported types and method signatures do not change.
- Do not modify `docs/branding/`, `protocol/fixtures/`, `src-core/`, `src-tauri/src/`, or any Rust file. Files touched outside `src/`: `index.html`, `vite.config.ts`, `src-tauri/tauri.conf.json`, `.prettierignore` (single added line `src/assets/`).
- CSP string unchanged; no `data:` URI in the build; no remote URLs (fonts, images) anywhere.
- Brand: vocabulary exactly Take, Job, Haul, Tip-off, No way in, Take a job, Chain, Charged stone, Master key. No exclamation marks, no emoji, no currency symbols. Monochrome chrome; color only from gems/glows. No bounce (only the two token easings), no particles, no sparkles/glitter, no space imagery.
- Motion: settings `reduced`, or `system` with OS reduced motion ⇒ no travel animation (no `translate`/`transform` keyframes); fades only; moves instant.
- Input locked while a script plays or an api call is pending.
- Accessibility: stones distinguishable by cut; full keyboard play; visible focus cursor (pearl); `aria-label` on stones; tip-off reachable by button and `H`.
- Gates green at the end of every phase: `pnpm lint`, `pnpm typecheck`, `pnpm format:check`, `pnpm test`, `pnpm build`, `pnpm build >/dev/null && cargo test --workspace`.
- ESLint `typescript-eslint` recommended: no `any` (use `unknown` + narrowing), no unused vars. Prettier style per `.prettierrc.json`; format only explicit `src/` paths.
- Template sample stays removed: no `greet` anywhere in `src`, `src-tauri/src`, `src-core/src`, `index.html`.

## Assumptions
- WebKitGTK/WebView2/WKWebView used by Tauri 2 support WAAPI, the individual `translate` CSS property and `clip-path: polygon`.
- `highScoreRank` and `stats` are not displayed in M4 (M5 shows them).
- Settings are read once at launch; M5's settings screen will change them through `api.setSettings` and a controller setter the M4 controller exposes (`applySettings(settings)`).
- Play time lost on abrupt window close is at most the last unflushed 30 s; acceptable.
- No job-complete pause/screen in M4: on `jobComplete` the controller proceeds straight to `nextJob()`.

## Out of scope
- Title screen, job intro/complete narration, No way in stats screen, high-score table, settings screen, job copy (all Milestone 5).
- Audio. Touch input. Browser/WebDriver e2e tests.
- Any change to game rules, the shell, protocol or fixtures.
- Editing `docs/branding/` or regenerating gem art.
- Release engineering (version, productName, icons, signing).

## Definition of Done (project)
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
# window min size
cmd: node -p "const w=require('./src-tauri/tauri.conf.json').app.windows[0]; [w.minWidth>=720, w.minHeight>=760].join()"
expect: true,true
# csp unchanged
cmd: node -p "require('./src-tauri/tauri.conf.json').app.security.csp"
expect: default-src 'self'; style-src 'self' 'unsafe-inline'
# page title
cmd: grep -c '<title>Jewel Thief</title>' index.html
expect: 1
# brand assets copied verbatim
cmd: diff -q docs/branding/tokens.css src/assets/tokens.css && diff -rq docs/branding/fonts src/assets/fonts && diff -rq docs/branding/gems src/assets/gems && echo same
expect: same
# no data URIs in build
cmd: pnpm build >/dev/null && grep -rEo 'data:(image|font|application)/' dist | wc -l
expect: 0
# gems and fonts emitted as files
cmd: pnpm build >/dev/null && echo "$(ls dist/assets | grep -cE '^(ruby|sapphire|emerald|topaz|amethyst|aquamarine|diamond)-[^.]+\.svg$') $(ls dist/assets | grep -cE '\.ttf$')"
expect: 7 3
# fixture script playback tested
cmd: [ "$(grep -rl 'playScript' src --include='*.test.ts' | xargs -r grep -l 'protocol/fixtures/script.json' | wc -l)" -ge 1 ] && echo yes
expect: yes
# api stays the only tauri importer
cmd: grep -rl '@tauri-apps/api' src --include='*.ts' | grep -v '\.test\.ts$' | grep -v '/test-support/'
expect: src/api.ts
# template sample removed
cmd: grep -rli greet src src-tauri/src src-core/src index.html | wc -l
expect: 0
# play the board
manual: in `pnpm tauri dev`, swap by click, drag and keyboard; illegal swaps revert; cascades, charged stones and master keys animate in order and the board matches the backend afterwards; HUD take/job/haul update; tip-off button and idle tip-off highlight a move; reduced motion removes travel animation
# brand look
manual: in `pnpm tauri dev`, the window is titled Jewel Thief; ink background, monochrome chrome, Bodoni/Inter load (no CSP errors in devtools console), board in a chamfered emerald-cut frame; charged stones show a lit inner ring/glow and master keys a colorless keyed stone, both distinct from every gem; nothing bounces
```
