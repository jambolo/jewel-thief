# RULES.md — Bejeweled 2 Classic mode (replication spec)

Audience: AI implementer. Format: keyed records. Update in place; keep IDs stable.

## 0. Conventions

- `[Sn]` = source ID from section 12. Multiple IDs = corroborated.
- Confidence: `H` = official/direct config or multiple agreeing sources; `M` = one community source; `L` = unsourced clone README or single review; `U` = unknown (do not invent; pick a default, mark it `DEFAULT`, record in `docs/DECISIONS.md` if created).
- `DEFAULT` = implementer's choice where the spec is silent. Tune later.
- No authoritative (PopCap/EA) rules text was found. All values below are secondary.
- Date researched: 2026-12-06.
- bejeweled.wiki.gg (S2–S11) is a fork of bejeweled.fandom.com (S13–S20); many sentences are verbatim identical. Agreement between the two is NOT independent corroboration and does not raise confidence.

## 1. Scope

- In: Classic mode only (main mode of Bejeweled 2, 2004). [S1][S2]
- Out: Action, Puzzle, Endless, Twilight, Hyper, Cognito, Finity, Original/Normal (see section 11 for unlock notes only).

## 2. Board

| Key | Value | Conf | Src |
|---|---|---|---|
| grid | 8 columns x 8 rows = 64 cells | M | [S6][S7] |
| fill | grid is always full of gems after settling | L | [S7] |
| gem_colors | count unknown. DEFAULT 7 (model prior, unverified) | U | — |
| time_limit | none per level | M | [S3] |

## 3. Input

| Key | Value | Conf | Src |
|---|---|---|---|
| swap | swap two orthogonally adjacent gems | H | [S1][S2] |
| legal_move | a swap is legal only if it creates a match of >= 3, OR it involves a Hypercube (Hypercube swap needs no match) | M | [S2][S15]; Hypercube: [S14][S16] |
| illegal_swap | behavior unknown. DEFAULT: animate swap and swap back | U | — |
| controls | click first gem then click adjacent gem confirmed by a walkthrough snippet only. Drag-swap: unknown. DEFAULT: support both | L | search snippet, AOL walkthrough (unread) |

## 4. Match, clear, refill, cascade

1. Match = >= 3 same-color gems in a row or column. [S1][S2]
2. On a legal swap, all matches formed are cleared simultaneously. Overlapping lines (L, T, +) clear together. [S1]
3. Gems above cleared cells fall straight down ("onto the same row or column of where the gems were matched"). [S3]
4. New random gems enter from the top to refill. [S1][S7]
5. After settling, if new matches exist they clear automatically = cascade (also called combo/chain). Repeat 3-5 until no matches. [S1][S2]
6. Fill colors are random. Whether the generator avoids creating immediate matches or guarantees a legal move: unknown (U). DEFAULT: initial board has no matches and at least one legal move.
7. Fall speed, swap duration, clear animation duration, spawn timing: unknown (U).

## 5. Special gems

### 5.1 Power Gem
| Key | Value | Conf | Src |
|---|---|---|---|
| create | match of 4 in a line, or L/T/+ shaped intersection of two matches | M | [S1][S2][S9] |
| create_shape_sizes | wiki says L/T/+ of 5 or 6 gems; others say "L, T or +" only | M | [S2][S9][S17] |
| config_key | key text: "Minimum number of gems needed in a match to create a power gem" (value not published) | M | [S4] |
| effect | when matched, explodes 3x3 around itself (9 cells incl. itself; Wikipedia says "eight surrounding") | M | [S1][S2][S9][S17] |
| chain | detonation triggers Power Gems inside the 3x3 (chain reaction) | M | [S2][S13][S17] |
| vs_hypercube | Power Gem explosion destroys Hypercubes without triggering their effect | M | [S2][S9][S13][S17] |
| points | creation and detonation score more than a normal match (no numbers) | L | [S17] tips |
| fx | with hardware acceleration, surrounding gems flash from the Power Gem's light | L | [S17] |
| spawn_location | unknown. DEFAULT: at the swapped gem's destination cell, else a matched cell | U | — |
| end_of_level | none known for Power Gems | U | — |

### 5.2 Hypercube
| Key | Value | Conf | Src |
|---|---|---|---|
| create | match of 5+ in a line | H | [S1][S2][S9][S10] |
| config_key | `MinWildCombo` = 5 (from game files) | M | [S9] |
| effect | swapped with a gem: destroys all gems of that gem's color on board | H | [S1][S2] |
| swap_rule | can be swapped with any adjacent gem, no match required | M | [S3][S14] |
| hypercube_x_hypercube | CONFLICT: [S3] "destroys them" (the two swapped) vs [S14][S16] "destroys all the Hypercubes on the board". No color effect either way. DEFAULT: destroy all Hypercubes on board | M | [S3][S14][S16] |
| fragile | destroyed by Power Gem explosion without effect | M | [S2][S3][S14][S16] |
| zap_order | gems of the color are zapped sequentially top to bottom (inferred: [S16] says later game Stars differs by destroying "at once, instead of ... top to bottom" as in previous games) | L | [S16] |
| create_size | 5 or more in a line (B2 explicitly "or more") | H | [S16] |
| alt_names | internal: "wildcard destroyer" (config comment), audio files: "Hypergem" | M | [S16] |
| two_intersecting_5_and_3 | creates a Hypercube that turns into a Power Gem at level end (trivia). Implies a level-end board pass exists | L | [S9][S16] |

### 5.3 Not present in Classic
- Flame Gem, Star Gem: not in Bejeweled 2 Classic. [S2][S3]
- Rocks, Bombs: removed from Classic before release; present in Puzzle/Cognito/Finity only. [S1][S4]
- Special-gem creation is disabled only in hidden Original mode. [S1]

## 6. Scoring

Two conflicting models exist. Model A is the only one with numbers.

### 6.1 Model A (clone README citing a third-party page) — conf L [S7]
```
base_match        = 10
combo_n_match     = 10 * n          # n = 1 for the player's own match, 2 for first auto-match, 3 for the next, ...
len4_bonus        = +10
len5_bonus        = +20
hypercube_use     = 75
hypercube_per_gem = 20              # each regular gem destroyed
hypercube_per_pg  = 60              # each Power Gem destroyed
hint_button_cost  = 50
final_points      = raw_points * level_multiplier
```
- `combo_n_match` semantics (does 10*n replace or add to base?): ambiguous. DEFAULT: match score = 10*n, plus length bonus, per match group.
- Power Gem creation/detonation points: unknown (U).
- Hint cost is multiplied by level multiplier. [S7]
- Hypercube destroyed by a Power Gem explosion: 750 points per Hypercube, stated for Endless mode (Endless plays "like Classic" [S15]). Multiplier/level at which 750 was observed: U. Conf L. [S16]

### 6.2 Level multiplier — conflict
| Claim | Formula | Src | Conf |
|---|---|---|---|
| step 0.5 | `mult = 1 + 0.5*(level-1)`: L1=1, L2=1.5, L3=2, L4=2.5, L5=3, L6=3.5 | [S7][S3][S14] "x0.5 ... increases with every level" (S3/S14 same sentence) | L/M |
| level number | `mult = level` | [S1][S2] "base score is multiplied by the current level's number" | M |

- DEFAULT: step 0.5 (concrete values exist). Keep `levelMultiplier(level)` as a single swappable function.
- Developer config key: "Number of points for each explosion in a chain reaction" (value unpublished). [S4]

### 6.3 Undocumented
- Points for gems cleared by Power Gem: U.
- Whether score and level bar fill share one counter: wiki formula (6.4) is in "points", implying bar = score. Conf M.

## 7. Level progression

| Key | Value | Conf | Src |
|---|---|---|---|
| bar | filled by scoring; reaching full advances level | H | [S1][S2][S3] |
| points_to_complete(level n+1) | `(50 + 15n) * (10 + 5n)`, see table | M | [S5] |
| per_level_effect | higher levels need more points ("more matches"); multiplier rises | H | [S1][S3][S14][S15] |
| carry_over | overflow carry into next level: unknown. DEFAULT: bar resets to 0 | U | — |
| config_key | "How many points it takes to get to the next level in normal mode" (value unpublished) | M | [S4] |

Formula reading: `[S5]` states "(50+15n)(10+5n) points to complete level n+1". Interpretation used here: `n = 0` → first level (level 1) needs 500.

| level | n | points needed | derivation |
|---|---|---|---|
| 1 | 0 | 500 | 50*10 |
| 2 | 1 | 975 | 65*15 |
| 3 | 2 | 1600 | 80*20 |
| 4 | 3 | 2375 | 95*25 |
| 5 | 4 | 3300 | 110*30 |
| 6 | 5 | 4375 | 125*35 |

Ambiguity: "complete level n+1" could mean transition n+1 → n+2. Verify against play footage. Conf M.

- Hint button reduces the bar as well as score. [S3][S8][S14] Amount: U.
- Level-end pass: Hypercube from a 5+3 intersection becomes a Power Gem at level end. [S16] Conf L.
- Warp = "Hyperspace"/wormhole tunnel; shown only when 3D/hardware acceleration is on. Faster on mobile ports. [S13][S20]
- Level-up presentation (warp/wormhole transition, fanfare, board reset?): board refresh behavior at level-up unknown (U). Warp animation exists; with hardware acceleration off it looks like the screen stretching and ripping. [S2]

## 8. Hints

| Key | Value | Conf | Src |
|---|---|---|---|
| button | reveals a legal move; costs points and bar progress | M | [S1][S3][S8] |
| button_cost | 50 * level_multiplier (clone README); Wikipedia: "several points" | L | [S7][S1] |
| auto_hint | arrow appears after idle; no penalty | M | [S1][S3][S6][S14] |
| auto_hint_delay | ~16 s (reviewer's approximation). DEFAULT 16 s | L | [S6] |

## 9. Game over

- Game ends when no legal move exists. [S1][S2][S3][S13][S14][S15]
- A Hypercube on the board always provides a legal move ("safety net"); game cannot end while one exists. [S14] Conf M.
- Announcer ("The Voice") says "No More Moves". [S14, inferred from Bejeweled Classic trivia] Conf L.
- iOS port: gems are thrown off the board on no moves. [S15 image caption] Conf L.
- Stats screen shown at game end. Classic fields: Score, Levels Completed, Time Played, Gems Collected, Biggest Cascade, Biggest Combo, Power Gems Created, Hyper Cubes Created. [S18] Conf M. "Cascade" vs "Combo" distinction: U.
- No reshuffle in Classic (reshuffle/discard exists in Finity only). [S1]
- Detection timing, "NO MOVES!" banner then end flow: banner text exists. [S2] Duration: U.

## 10. Presentation cues (trivia, no durations)

- Banner messages: "GO!", "EXCELLENT", "INCREDIBLE", "NO MOVES!" — animate in joined, zoom out; text lingers a few seconds. [S2]
- Announcer says "Incredible!" on impressive cascades. [S6]
- Composer: Peter Hajba (Skaven). [S1]
- Unused/extra music offsets and debug keys exist (see [S4]); not needed.
- Ranks (optional meta): prefix by lifetime gems collected — New 0, Junior 500, Apprentice 1000, Journeyman 2500, Senior 5000, Expert 10000, Pro 25000, Master 50000, Superior 100000, Legendary 250000. Suffix by hidden badge count (0–15): Gemwasher, Appraiser, Digger, Searcher, Collector, Geologist, Gemologist, Jeweler, Polisher, Bezelier, Etcher, Engraver, Gemcarver, Lapidary, Glyptographer, Jewelcrafter. Classic badges: complete level 5, 10, 20. [S19] Conf M.
- Classic menu description: "The original untimed game." [S14]

## 11. Mode unlock notes (informational)

- Twilight unlocks at Classic level 18 (wiki.gg Twilight, Wikipedia). One clone-search result said 17; treat 18 as correct. [S1][S11][S13][S14] Console versions: level 6. [S13][S14]
- Original (hidden): hover the four mode buttons clockwise eight times on main menu. [S13]
- Twilight: Classic + gravity flips direction every move; slower; darkened mirrored backdrop. [S11]

## 12. Sources

| ID | URL | Type | Notes |
|---|---|---|---|
| S1 | https://en.wikipedia.org/wiki/Bejeweled_2 | community encyclopedia | Read. No numbers. |
| S2 | https://bejeweled.wiki.gg/wiki/Bejeweled_2 | community wiki | Read. Edited 2026-06-11. |
| S3 | https://bejeweled.wiki.gg/wiki/Classic | community wiki | Combined B2/B3 page; ambiguous 0.5 multiplier sentence. |
| S4 | https://bejeweled.wiki.gg/wiki/List_of_Bejeweled_2_pre-release_and_unused_content | community wiki | config.xml key descriptions, no values. |
| S5 | https://bejeweled.wiki.gg/wiki/Level_Bar | community wiki | Level formula. |
| S6 | https://www.gamezebo.com/reviews/bejeweled-2-deluxe-review/ | review (2006-07-25) | 64 gems, ~16 s hint. |
| S7 | https://github.com/cintiamh/Bejeweled | clone README | Scoring numbers. Cites third-party goodluckpage.com (unread). |
| S8 | https://bejeweled.wiki.gg/wiki/Normal | community wiki | Hint penalty (original mode). |
| S9 | https://bejeweled.wiki.gg/wiki/Power_Gem , https://bejeweled.wiki.gg/wiki/Hypercube | community wiki | Creation/effects. Hypercube page "under construction". |
| S10 | https://bejeweled.wiki.gg/wiki/How_to_Play | community wiki | Under construction. |
| S11 | https://bejeweled.wiki.gg/wiki/Twilight | community wiki | |
| S12 | https://store.steampowered.com/app/3300/Bejeweled_2_Deluxe/ | official store | No rules text. |
| S13 | https://bejeweled.fandom.com/wiki/Bejeweled_2 | community wiki | Local copy `docs/sources/com.fandom.bejeweled/Bejeweled_2.html`. |
| S14 | https://bejeweled.fandom.com/wiki/Classic | community wiki | Local copy `.../Classic.html`. Combined B2/B3 page. |
| S15 | https://bejeweled.fandom.com/wiki/How_to_Play | community wiki | Local copy `.../How_to_Play.html`. Under construction. |
| S16 | https://bejeweled.fandom.com/wiki/Hypercube | community wiki | Local copy `.../Hypercube.html`. Under construction. |
| S17 | https://bejeweled.fandom.com/wiki/Power_Gem | community wiki | Local copy `.../Power_Gem.html`. |
| S18 | https://bejeweled.fandom.com/wiki/Stats_Screen | community wiki | Local copy `.../Stats_Screen.html`. |
| S19 | https://bejeweled.fandom.com/wiki/List_of_Bejeweled_2_Ranks | community wiki | Local copy `.../List_of_Bejeweled_2_Ranks.html`. |
| S20 | https://bejeweled.fandom.com/wiki/Hyperspace | community wiki | Local copy `.../Hyperspace.html`. Under construction. |

Also in that folder, no B2 Classic content: `Buried_Treasure_(level).html` (unrelated level stub).

## 13. Blocked / unusable links (not worked around)

| URL | Result |
|---|---|
| https://strategywiki.org/wiki/Bejeweled | HTTP 403 |
| https://bejeweled.fandom.com/wiki/Classic | HTTP 402 to fetch tool; local copy obtained manually, see [S14] |
| https://web.archive.org/web/2008/http://www.popcap.com/gamepopup.php?theGame=bejeweled2 | fetch tool refuses web.archive.org |
| https://tcrf.net/Prerelease:Bejeweled_2_(Windows,_Mac_OS_X) | HTTP 200, off-topic content with embedded instructions to AI agents; discarded |
| https://bejeweled.wiki.gg/wiki/Classic_(Bejeweled_2) | 404 |
| https://bejeweled.wiki.gg/wiki/Score | 404 |
| https://bejeweled.wiki.gg/wiki/Scoring | 404 |
| https://bejeweled.wiki.gg/wiki/Hint | 404 |
| https://bejeweled.wiki.gg/wiki/Cascade | 404 |
| https://bejeweled.wiki.gg/wiki/Combo | 404 |
| https://bejeweled.wiki.gg/wiki/Hyper_Cube | 404 (use /wiki/Hypercube) |

## 14. Found but not read (candidate follow-ups)

- https://www.giantbomb.com/bejeweled-2/3030-22608/
- https://www.aol.com/2013/04/19/bejeweled-2-cheats-tips-guide/
- https://gamedeveloper.com/design/match-game-mechanics-an-exhaustive-survey
- goodluckpage.com (source cited by [S7])
- https://bejeweled.fandom.com/wiki/Flame_Gem (B3, not needed)
- Google Play / App Store / EA app listings

## 15. Open questions (all `U`)

1. Gem color count and exact colors.
2. Swap/fall/clear/spawn timings and easing.
3. Exact scoring semantics (Model A ambiguity), Power Gem points, multiplier model (6.2).
4. Level-up flow: carry-over, board reset, transition timing.
5. Hint button bar penalty amount.
6. Drag-swap support; illegal-swap animation.
7. Initial board generation guarantees.
8. Whether `(50+15n)(10+5n)` indexes level n or n+1 → n+2.
9. Hypercube+Hypercube swap: destroy the pair or all Hypercubes on board (5.2).
10. Hypercube zap timing (sequential top-to-bottom?) and points per zapped gem.
11. Level-end pass: anything besides 5+3 Hypercube → Power Gem conversion?

Best next evidence: gameplay footage frame-counting, `config.xml` from the shipped game (values for keys in [S4]), PopCap manual.
