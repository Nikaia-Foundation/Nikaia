Result: partial
Pushed: local 870680cfae (proven-index: under cargo kani, the proof checks without their formatting, Part of #2724)
Tests: proven-index unit tests 7 ok; clippy -D warnings clean; nikaia fast build ok; pre-push green; by hand, cargo kani (-Z loop-contracts -Z function-contracts) on the scratch crate with the real nikaia-std: #2721's any_vec harness now passes (before: CBMC OOM); hand-written invariants pass for a while over a counter and for a for over 0..xs.len()
Gate: green
Deviation: none in the commit; items 1-4 (walk records the invariant, Rust spelling, unwound plus #[kani::unwind(9)], weakened-invariant hook) not built, the context limit reached first
Found: under cargo kani, a for loop's invariant that names the for binding (k == l + kani::index) fails "Check invariant after step": Kani evaluates the pattern variable at nth(index), past the end on the last step; the facts must leave out the bindings and the k < len bound (Kani adds kani_index <= len itself); probe: for k in 0..xs.len() with #[kani::loop_invariant((k as i128) == (kani::index as i128))] gives FAILURE, without it SUCCESS; cause in Kani's for-loop contract desugaring (suspected), not in Nikaia, recorded for item 2's spelling
Needs: none
Changelog: none
Issue: met I1-I13; To build sizable for one run (walk, Rust plumbing, emitter, 4 tests, Kani runs); item 4's .stderr needs cargo-kani on CI, which the issue does not say
Comment: #2724 Builder notes for the rest. Spelling verified under Kani: int terms as (x as i128); X#N as (on_entry(X) as i128); while #turn as ((c as i128) - (on_entry(c) as i128)); for #turn as (kani::index as i128); attribute #[cfg_attr(kani, kani::loop_invariant(F1 && F2 ...))] on the line before the loop; facts naming a for binding left out. Plan: BoundsContext.kani (from bounds_proven's new param via project::kani_asked), BoundsWalk/BoundsProven/BoundsAllProven kani_loops: BTreeMap[i64, String] keyed by the loop's span.start, recorded in bounding_for (~12661) and bounding_while (~10070) after the invariant pushes; EmitContractsProven gets loops plus weaken (NIKAIA_KANI_WEAKEN); emit_stmt writes the attribute in emit_stmt_for and the While arm; kani_mode_off_writes_the_same_rust's filter drops the new lines.
Friction: one CBMC OOM search cost about 40 turns: proven::read's formatted debug_assert message and checked_add beside unchecked_add blew up CBMC on every loop, fixed in 870680cf
Disk freed: scratch k/target 507M removed; target/nikaia-project-tests 1.1G; / 8.9G free of 252G; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
