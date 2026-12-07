# jewel-thief — Project Ledger

## Project
- project-name: jewel-thief
- artifacts-dir: docs
- project-plan: docs/PLAN.md
- develop-branch: develop
- current-milestone: 2
- plan-revision: 2 (2026-12-06, before any milestone started)
- dod-file: docs/PLAN.md — pass this path to every `dod-run.sh --file` (not `docs/jewel-thief-project-plan.md`)
- open-rule-questions: Q1–Q20, all unresolved; interim choices in docs/PLAN.md "Open rule questions". Resolve only between milestones; a change after Milestone 2 merges reopens the core rules, tests and the pinned `--tuning` DoD line.

## Milestones
| # | Name | Status  | Branch | Merge commit | Notes |
|--:|------|---------|--------|--------------|-------|
| 1 | Core board engine | done | milestone/1-core-board | 6706efc | archive/jewel-thief-m1; rev 2: phase and seed in state; one `clear` per match group |
| 2 | Specials, scoring and jobs | pending | | | rev 2: per-match-group scoring; interim rule choices; `jobComplete` phase; DoD adds `--tuning` |
| 3 | Shell protocol and persistence | pending | | | rev 2: `protocol/fixtures/`; game-over lifecycle and `highScoreRank`; `.prettierignore`; DoD adds format, fixtures, case-insensitive greet check |
| 4 | Playable board UI | pending | | | rev 2: idle tip-off 16 s; resume in any phase; tests mocked from fixtures |
| 5 | Screens, narration and records | pending | | | rev 2: DoD adds narration-files check; high-score highlight by `highScoreRank` |

## Events
<!-- lead-developer appends: milestone | event (planned / phase N done / evaluated /
     merged / escalated) | detail — for planned and phase N done, detail carries each
     agent invocation's reported tokens, tool uses, and duration -->
- | plan revised | 2026-12-06, revision 2, no milestone started. Rules now follow docs/RULES.md with interim choices Q1–Q20 chosen by the user (Q1–Q8) or defaulted (Q9–Q20). Added game phase, game-over lifecycle, shared protocol fixtures, `--tuning` DoD line, stricter greet and narration checks. Milestone names, slugs, order and dependencies unchanged.
1 | planned | planner: 46063 tokens, 11 tool uses, 206.8 s; 1 phase (Plain-stone engine), commit 91863eb
1 | phase 1 done | decomposer: 77920 tokens, 21 tool uses, 370.1 s (8 steps, commit 06bf8e6); supervisor: 45753 tokens, 27 tool uses, 295.5 s (8/8 steps merged, no revisions, phase DoD 10/10)
1 | evaluated | milestone DoD PASS 6/6; milestone ledger current-phase done
1 | merged | squash 6706efc on develop; branch deleted; tag archive/jewel-thief-m1
