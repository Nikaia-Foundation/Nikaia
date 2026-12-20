Result: blocked
Pushed: none
Tests: measured logic `check --bounds src/sv_simplex.nika`, cold (NIKAIA_NO_CACHE=1, empty cache), HEAD 179c5dae9, env-gated timing build: committed book wall 146.5 s, opened rules_settle 76.0 s (fields 28.4 + returns 43.4 + opened-proven 4.2), opened walks 6.4 s, closed 19.6 s; no book wall 191.2 s, opened rules_settle 48.0 s, closed 66.1 s; refreshed book (unlocked `build` of a copy) wall 55.0 s, opened rules_settle 1.7 s, opened total 4.2 s, closed 11.8 s
Gate: green
Deviation: nothing built; the step-1 stop applies in substance, since with a current committed book the opened rules_settle is 1.7 s, far under 15 s
Found: none
Needs: supervisor decision: close #4240 (its 76 s comes from logic's stale committed nikaia.proofs, which the driver's drive_ledgers refreshes before each push) or re-file it against the residual first-time and returns-read misses
Changelog: none
Issue: wrong I7: the per-check cache (rules_check_once with context.around.checked) already hits across rounds (opened-found 7134 hits, 2102 absent keys, 1543 returns-read changes); the opened cost is bp_pre_walks running BP_BOOK_ALONE and then BP_SEARCH for all 8 files, because packages/logic/nikaia.proofs at 179c5dae9 lacks 275 entries (`build --locked` fails, e.g. logic_alethe.nika:133 lg_inserted; an unlocked build adds 4220 lines and removes 0)
Comment: #4240 Measured at 179c5dae9 (logic sv_simplex, cold): with the committed book, the opened rules_settle is 76.0 s, because that book is stale by 275 questions, so the opened phase's book-alone trial is not adopted and the search walks run again (BOOK_ALONE 26 s + SEARCH 54 s). With the book refreshed, the opened rules_settle is 1.7 s and the opened phase 4.2 s in total. The rules cache already hits across rounds (7134 hits against 3645 misses).
Friction: the committed logic book was stale at HEAD while the brief measures "the committed book"; the step-1 figure measured the stale book, not the rule search
Disk freed: /tmp/claude/issue-4240 removed (instrumented binaries, 3 logic copies); target/nikaia-project-tests 1.2G; / 35G free of 252G; no new cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Needs: #4248
Supervisor: 2026-12-20: accepted; #4240 and #4248 closed (stale book, nothing to build).
