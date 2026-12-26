Result: done
Body: Already fixed on develop by "ledger: prove a unit's bounds with the result summaries its check proves" (3ca6b0dce, Fixes #2684): panics::infer hands bounds::proven_for_lowering the facts with_summaries (contracts/panics.rs) proves, so the question key matches the lowering's. Check on develop c0db999fd ($NIKAIA_OLD, uncached salt, `git archive` copy of packages/logic, `nikaia check src/main.nika`, gdb breakpoints on nikaia::bounds::proven_for_lowering/proven_taken/proven_asked): 30 units reach proven_taken, the ledger proved 24 and all 24 are taken; the lowering walks only the 6 units nika::panics_worth leaves out of the ledger's proof, and each of those walks takes at most 0.01 s (gdb FinishBreakpoint timing), against the 45.1 G Ir re-proof the Found measured. Whole check 61.9 s under gdb. Pinned by the test from that commit, a_task_whose_index_a_private_summary_proves_needs_no_throws, whose panics column depends on the summaries in the ledger's proof. Nothing committed.
Pushed: none
Tests: a_task_whose_index_a_private_summary_proves_needs_no_throws (--both-settings, $NIKAIA_OLD) ok; gdb count of the proof takes on packages/logic as in Body
Gate: green
Deviation: the Done-when figure "proven_taken hits on all 29 logic units" holds as 24 of 24 ledger-proved units taken; the 6 other units of the 30 are never proved by the ledger (panics_worth leaves them out), so the lowering's own walk is their only proof and costs under 0.01 s each; measured with gdb counts instead of callgrind
Found: none
Needs: none
Changelog: none
Issue: broke I13: the Found was filed after 3ca6b0dce (#2684) had already built the decision this issue's comment names, and the issue does not cite #2684; wrong I7: the cause (the ledger's check computes no summaries) is true of check_for_the_ledger but no longer reaches the lowering, since with_summaries proves them for the ledger's proof
Owner: none
Comment: none
Friction: `nikaia check` needs a FILE (the Found named `nikaia check` on packages/logic with no file; the commit for #2451 names `src/main.nika` on a copy without target/)
Disk freed: target/nikaia-project-tests 1.3G, / 9.1G free; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-12: accepted (already fixed by 3ca6b0dce, Fixes #2684; issue closed by hand)
