Result: blocked
Files: none
Commit: none
Fixes: none
Pushed: none
Tests: probe run with target/fast/nikaia on develop 5dbc5405e: `use std::bigint` / `let c = bigint::BigInt::of(5).add_own(bigint::BigInt::of(7))` already draws NK1171 "`bigint::BigInt` has no method called `add_own`", because develop has no twins
Gate: green
Deviation: none
Found: the twins add_own/sub_own/neg_own/abs_own and the ledger commit a42aa1c9 the issue blames are not on develop or origin/develop (`git grep add_own origin/develop -- crates/nikaia-std/` finds nothing). They exist only on the local branch perf-bigint-unlanded (6 commits past origin/develop, `pub fn add_own(keep self, other: ref BigInt) -> BigInt sync` at bigint.nika:613) and on origin/ci/performance, which is the open work of "BigInt arithmetic works in a dead operand's buffer" (#2823)
Needs: #2823
Changelog: none
Issue: broke I2: the issue depends on the unlanded #2823 work (its probe, To build items 1, 3 and 4, and the tests bigint_add_at_last_use and tethers_narrate_consuming_twins all need the twins) but carries no `Needs #2823`, and its probe reports what a42aa1c9 gives, a commit that is not on develop
Owner: none
Comment: #2823 the twins' ledger entries in a42aa1c9 (branch perf-bigint-unlanded) make add_own/sub_own/neg_own/abs_own nameable by a program, against ADR-text-reuse-1 D6; the fix for that is #2837, which waits for this work to land
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #2823, #3255
