# jewel-thief — Project Ledger

## Project
- project-name: jewel-thief
- artifacts-dir: docs
- project-plan: docs/PLAN.md
- develop-branch: develop
- current-milestone: done
- plan-revision: 2 (2026-12-06, before any milestone started)
- dod-file: docs/PLAN.md — pass this path to every `dod-run.sh --file` (not `docs/jewel-thief-project-plan.md`)
- open-rule-questions: Q1–Q20, all unresolved; interim choices in docs/PLAN.md "Open rule questions". Resolve only between milestones; a change after Milestone 2 merges reopens the core rules, tests and the pinned `--tuning` DoD line.

## Milestones
| # | Name | Status  | Branch | Merge commit | Notes |
|--:|------|---------|--------|--------------|-------|
| 1 | Core board engine | done | milestone/1-core-board | 6706efc | archive/jewel-thief-m1; rev 2: phase and seed in state; one `clear` per match group |
| 2 | Specials, scoring and jobs | done | milestone/2-specials-scoring | 2429937 | archive/jewel-thief-m2; rev 2: per-match-group scoring; interim rule choices; `jobComplete` phase; DoD adds `--tuning` |
| 3 | Shell protocol and persistence | done | milestone/3-shell-protocol | a5314a1 | archive/jewel-thief-m3; rev 2: `protocol/fixtures/`; game-over lifecycle and `highScoreRank`; `.prettierignore`; DoD adds format, fixtures, case-insensitive greet check |
| 4 | Playable board UI | done | milestone/4-board-ui | af9364d | archive/jewel-thief-m4; reduced motion not play-tested (user chose to proceed); rev 2: idle tip-off 16 s; resume in any phase; tests mocked from fixtures |
| 5 | Screens, narration and records | done | milestone/5-screens-narration | 30c64fb | archive/jewel-thief-m5; rev 2: DoD adds narration-files check; high-score highlight by `highScoreRank` |

## Events
<!-- lead-developer appends: milestone | event (planned / phase N done / evaluated /
     merged / escalated) | detail — for planned and phase N done, detail carries each
     agent invocation's reported tokens, tool uses, and duration -->
- | plan revised | 2026-12-06, revision 2, no milestone started. Rules now follow docs/RULES.md with interim choices Q1–Q20 chosen by the user (Q1–Q8) or defaulted (Q9–Q20). Added game phase, game-over lifecycle, shared protocol fixtures, `--tuning` DoD line, stricter greet and narration checks. Milestone names, slugs, order and dependencies unchanged.
1 | planned | planner: 46063 tokens, 11 tool uses, 206.8 s; 1 phase (Plain-stone engine), commit 91863eb
1 | phase 1 done | decomposer: 77920 tokens, 21 tool uses, 370.1 s (8 steps, commit 06bf8e6); supervisor: 45753 tokens, 27 tool uses, 295.5 s (8/8 steps merged, no revisions, phase DoD 10/10)
1 | evaluated | milestone DoD PASS 6/6; milestone ledger current-phase done
1 | merged | squash 6706efc on develop; branch deleted; tag archive/jewel-thief-m1
2 | planned | planner: 89034 tokens, 20 tool uses, 391.6 s; 2 phases, commit 700d258
2 | phase 1 done | decomposer: 148274 tokens, 26 tool uses, 639.8 s (9 steps, commit 52cfa53); supervisor: 55517 tokens, 30 tool uses, 313.4 s (9/9 steps merged, p1-03 1 retry after an in-flight acceptance-grep correction, phase DoD 7/7)
2 | phase 2 done | decomposer: 99444 tokens, 18 tool uses, 324.7 s (4 steps, commit 6658207); supervisor: 40381 tokens, 20 tool uses, 277.6 s (4/4 steps merged, p2-02 1 retry after an in-flight step-spec correction, phase DoD 10/10)
2 | evaluated | milestone DoD PASS 7/7; milestone ledger Phases 1–2 complete, all 13 steps done; its current-phase reads 3 (not `done`) though the roadmap has 2 phases
2 | merged | squash 2429937 on develop; branch deleted; tag archive/jewel-thief-m2
3 | planned | planner: 96238 tokens, 20 tool uses, 439.0 s; 2 phases, commit 51429a4
3 | phase 1 done | decomposer: 88486 tokens, 23 tool uses, 336.4 s (5 steps, commit e682383); supervisor: 47381 tokens, 21 tool uses, 489.4 s (5/5 steps merged, no retries, phase DoD 14/14)
3 | escalated | phase 2 supervisor returned needs-human for the phase manual item `app launches`; user confirmed 2026-12-06 (window opens, new_game returns a snapshot, resume_game after relaunch returns the same seed and board)
3 | phase 2 done | decomposer: 63323 tokens, 13 tool uses, 191.7 s (4 steps, commit 4319d8d); supervisor: 43787 tokens, 17 tool uses, 297.9 s (4/4 steps merged, no retries, phase DoD 14/14 automated) + 28269 tokens, 3 tool uses, 20.7 s (recorded the manual confirmation, closed the phase)
3 | evaluated | milestone DoD PASS 9/9 (run at ee25bbe; only the milestone ledger changed after); milestone ledger current-phase done
3 | merged | squash a5314a1 on develop; branch deleted; tag archive/jewel-thief-m3
4 | planned | planner: 98459 tokens, 33 tool uses, 421.2 s; 2 phases, commit 5cf24ea. Planner notes: spawn step field is `colors` in the code (PLAN.md Architecture says `stones`); `.prettierignore` gains `src/assets/` (outside the milestone's listed scope) so copied brand files stay byte-identical
4 | phase 1 done | decomposer: 108791 tokens, 28 tool uses, 439.2 s (8 steps, commit a0caf76); supervisor: 43487 tokens, 23 tool uses, 196.2 s (8/8 steps merged, no retries, phase DoD 16/16)
4 | escalated | phase 2 supervisor returned needs-human for the manual item `play the board`; user answered 2026-12-06: "Everything works, except that i wasn't able to check reduced motion. Let's continue anyway."
4 | phase 2 done | decomposer: 112714 tokens, 19 tool uses, 432.7 s (6 steps, commit e923e83); supervisor: 40500 tokens, 19 tool uses, 197.1 s (6/6 steps merged, no retries, phase DoD 12/12 automated) + 27588 tokens, 3 tool uses, 11.7 s (recorded the manual answer, closed the phase)
4 | evaluated | milestone DoD PASS 7/7 + 1 manual (run at c574d96; only the milestone ledger changed after). Manual `play the board`: confirmed by the user except "reduced motion removes travel animation", unverified and accepted by the user's decision; still owed at the project DoD manual item `brand and motion`
4 | merged | squash af9364d on develop; branch deleted; tag archive/jewel-thief-m4
5 | planned | planner: 91967 tokens, 29 tool uses, 343.8 s; 1 phase, commit 91ff4f7. Planner note: on No way in, record_play_time is sent only when the flushed seconds are above 0 (an M4 test requires positive values)
5 | phase 1 done | decomposer: 125739 tokens, 33 tool uses, 545.2 s (11 steps, commit a96e7f0); supervisor: 47611 tokens, 29 tool uses, 315.1 s (11/11 steps merged, s09 1 retry after a two-commit worker miss, phase DoD 18/18)
5 | evaluated | milestone DoD PASS 8/8 + 1 manual; manual `game loop` confirmed by the user 2026-12-06; milestone ledger current-phase done
5 | merged | squash 30c64fb on develop; branch deleted; tag archive/jewel-thief-m5
- | project done | project DoD on develop at 30c64fb: PASS 12/12 + 2 manual. Manual `full playthrough` and `brand and motion` (incl. reduced motion, which was left unchecked at M4) confirmed by the user 2026-12-06, tested on the milestone/5-screens-narration tip (same source tree as the squash)
