Result: blocked
Pushed: none
Tests: none run (nothing committed); measurement only: an instrumented scratch build of lowered `bounds_walk.rs` at c5e937598 (counter in `bounding_past_loop`, reset per `bounding_pass`), then the file was restored by name and the binary rebuilt from HEAD
Gate: green
Deviation: item 1 was measured with a scratch Rust counter in the lowered file rather than built in Nikaia behind `NIKAIA_BOUNDS_MEMO=count` with its test, because item 1's own stop condition met first and the memo was not built
Found: the repeated walks within a pass that this memo targets have mostly gone since the issue was measured at 15c267871: `NIKAIA_MEMO_PROBE=1 nikaia check --bounds packages/logic/src/sv_strategy.nika` (c5e937598) now makes 3271 calls of `bounding_past_loop` in 872 passes (7989 before). Keyed coarsely on position (block, from, walk.at, past_trial) plus fact texts with every `#N` renamed in order, `facts.ints`, `written`, `poisoned` and `bound`, only 16 calls repeat in 10 passes. They and the calls below them come to 47 skippable calls (1.4 %; before, 2537 of 7989, 32 %). That key leaves out walk state, so it can only find more repeats than the exact key, never fewer: 1.4 % is a ceiling. loops3 (from the issue) gives 7 calls and 0 repeats in each of its 14 passes. A nested shape (an outer loop holding two loops in a row, then a fourth loop) gives 6 calls and 0 repeats in each of 14 passes. Cause traced: the trial walks of #2918 and #3111 (`past_trial`, `trial_settled`, `bounding_past_whole`) now leave out repeated walks past a loop; no decision yet on whether an exact memo is worth building for at most 1.4 %
Needs: supervisor decision: close #2697 as overtaken by #2918, #3111 and #2711, or keep it for an exact memo worth at most 1.4 % of the calls on sv_strategy
Changelog: none
Issue: wrong I7: the 1760 repeats within a pass that the issue measured at 15c267871 are not there at c5e937598: at most 16 repeats and 47 skippable calls of 3271 on sv_strategy, after the trial walks of #2918 and #3111 (code that came after the issue was written); broke I3: *Today* does not name the trial state `past_trial`, `past_skipped` and `trial_settled`, which a complete key would also need
Comment: #2697 Measured at c5e937598 (scratch counter in `bounding_past_loop`, coarse key = position + fact texts with every `#N` renamed + ints/written/poisoned/bound, which can only find more repeats than the exact key): sv_strategy.nika makes 3271 calls in 872 passes, with 16 repeats within a pass and 47 skippable calls (at most 1.4 %, against 32 % at 15c267871); loops3 and a nested shape show 0 repeats. Item 1's stop condition is met; the trial walks of #2918 and #3111 took the repeats away.
Friction: none
Disk freed: none; target/nikaia-project-tests 2.0G, / 36G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Needs: #3438
