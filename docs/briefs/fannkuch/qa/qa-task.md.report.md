Result: done
Files: packages/logic/src/sv_ask.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_ask.rs
Commit: sv_ask: the compiler's questions use the hand pick's pipeline, not the strategy table's rows
Body: The red step was a_shift_a_flip_and_a_quotient_are_numbers_the_walk_bounds (`pairs[l ^ 1]` checked), red on the batch's base (4d56137e6), not on the fannkuch commits. Cause: the strategy table (b6a6bf20f, #4021) is on by default, and its `d-lin-small-sparse` row leaves the walk's `l ^ 1` question unknown; the answer was then kept in the user proofs cache (~/.cache/nikaia/proofs), where an unknown of the same PROOFS_SOLVER is read as is. `sv_ask` now runs the new engine with `table=false` (`sv_ask_engine`): old binary with NIKAIA_NO_CACHE=1 gives `checked`, this one `proved`. I also removed the 18366 `unknown` files of that cache (regenerable) so the stale answer is searched again.
Pushed: local 46c3aad84344cf75279941fdbb033063b6a4a06a
Tests: nikaia test --filter a_shift_a_flip ok (failed before, also on target/bins/114b979b327d); --filter bounds_ 47 ok in tests/compiler; lower-std fixpoint; cargo fmt
Gate: green
Deviation: none
Found: An unknown answer is kept across solver changes: `PROOFS_SOLVER` ("fourier-motzkin-2+sv-1") did not change when the strategy table changed what the engine answers, so the user cache and nikaia.proofs ledgers keep an unknown the new solver would prove; probe: `NIKAIA_NO_CACHE=1 nikaia check --bounds` of tests/compiler/tests/a_shift_a_flip_and_a_quotient_are_numbers_the_walk_bounds.nika (proved) against the same with the stale cache (checked); bumping the string invalidates about 9000 unknown ledger entries, so no decision yet on how a solver change should retire unknowns; suspected: proofs_answers.nika proofs_read.
Needs: none
Changelog: Solver - A bounds question is answered by the hand pick's pipeline, not the offline strategy table's rows, which left `l ^ 1` under `0 <= l < 2 * n` open.
Issue: complete
Owner: none
Comment: none
Friction: the failure came from a user-level cache outside the repository; the first hour went to the solver before NIKAIA_NO_CACHE=1 showed it
Disk freed: 18366 unknown cache files in ~/.cache/nikaia/proofs
Reviewed: 159ab4692a3478742f7b88f231e46701764df8ebacc42adba80c98f2aa8031c3
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
