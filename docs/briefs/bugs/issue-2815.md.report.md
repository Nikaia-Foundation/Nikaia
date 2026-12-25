Result: done
Files: crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/buffers.rs tests/compiler/tests/views_mut_parameter_source_after_target.nika tests/compiler/tests/views_mut_parameter_source_after_target.stdout
Commit: A view stored through a mut parameter keeps a source declared after the target
Body: buffers.nika: `stored_arguments` now flows the origins of an argument the caller made before the call (not only one made in the call) into the root of the `mut` place a contract `stores` entry names (ADR-views-v4 D32, ADR-tether-v1 D27), so a source declared after the target goes into the frame's keep instead of being a rustc ICE; `call_origins` hands each argument's origins down through `made_arguments`; a struct literal of its own that owns text is a holder (`struct_made_here`, beside `struct_made_by` for calls), and a whole holder struct handed to a callee is an origin for a store, and for the result only where the contract's `borrows` names that parameter (`held_whole`), so callees with unknown borrows add no keeps (an earlier broader rule added keeps to check_compare and fold_bound; the narrowed one leaves every other lowered file unchanged)
Fixes: #2815
Pushed: local 817fe5ec885c007932094766570b3023763d4d14
Tests: new tests/compiler/tests/views_mut_parameter_source_after_target (String and struct-field shapes) fails on the unfixed compiler $NIKAIA_OLD (5e55b8637) with NK1343 "`s` does not live long enough" and "`n` does not live long enough", passes now; `nikaia test --both-settings --project tests/compiler --filter mut_parameter --filter lent_struct --filter lent_text --filter views_ --filter stored` 113 passed 0 failed; probes of the issue shape, a struct from a literal and from a call, D9 push shapes all print `abc def`; `nikaia test --std --filter buffers` ok; lower-std fixpoint stable (only lowered.rs and lowered/buffers.rs change); cargo fmt, clippy -D warnings clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A view a callee stores through a `mut` parameter now keeps its source alive when the source was declared after the target: the buffer moves into the caller's keep (ADR-views-v4 D32) instead of an internal compiler error (NK1343)
Issue: rules-gap: the issue named no suspected cause; traced to `stored_arguments` in buffers.nika, which put only arguments made in the call into the keep, and to struct literals not counted as text holders
Owner: none
Comment: none
Friction: none
Disk freed: none (cache target/nikaia-project-tests 2.0G at its limit, / 13G free of 252G, no new entry over 100 MB, no clone or nikaia-scratch to delete)
Reviewed: 2bb9b62c32dc5d6bcf2d8cebcbdc1fa78ca3413794ac8e9802ccd8f0ef204001
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
