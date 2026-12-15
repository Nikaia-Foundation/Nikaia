Result: done
Files: crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_scope.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/prover_scope.nika crates/nikaia-std/src/compiler/prover_walk.nika tests/compiler/tests/a_path_guard_goes_where_a_call_may_change_the_name.nika tests/compiler/tests/a_path_guard_goes_where_a_call_may_change_the_name.stderr tests/compiler/tests/a_path_guard_goes_where_a_call_may_change_the_name.stdout tests/compiler/tests/a_path_guard_holds_past_a_call_handed_the_name.nika tests/compiler/tests/a_path_guard_holds_past_a_call_handed_the_name.stderr tests/compiler/tests/a_path_guard_holds_past_a_call_handed_the_name.stdout
Commit: A name bound without mut keeps its named properties past a call handed it, so a path guard holds after fs::exists(key, ...) or root.join(key) (ADR-381 D2, ADR-306 D17, ADR-raw-sinks-1 D14)
Body: The probe failed on HEAD 9231ef583 (NK1308 at the joined `fs::exists` after `fs::exists(key, fs::Root::Dir("."))` or `fs::Root::Dir("c").join(key)`). Traced: prover_walk.nika prover_follow_elements drops a property where prover_property_changed (elements_change, bounds_basic.nika Seek::ElementsChanged via any_holds_path) sees the name as a call's argument. A binding without `mut` cannot be handed to a `mut` parameter (NK1139), so no call can change it. The fix is a new ProverScope.fixed set (names bound by a `let` or parameter without `mut`, and `self` when it is not mut; rebind clears it), and prover_property_changed answers false for a base rooted there. Only binding the name again drops the property now. A `let mut` handed to a `mut` parameter still drops it (second test).
Fixes: #2450
Tests: new a_path_guard_holds_past_a_call_handed_the_name (an empty .stderr pins no warning; FAILED on the unfixed binary, passes --both-settings) and a_path_guard_goes_where_a_call_may_change_the_name (NK1308 kept for a let mut at a mut parameter, passes --both-settings); filters a_path_guard, a_guarded, a_function_handing, raw_sink, root_join green on both settings; lower-std fixpoint clean; clippy -D warnings clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A path guard holds past a call handed the guarded name: what `path::is_component(key)` (or any named property) proves of a binding without `mut` stays known after `fs::exists(key, ...)`, `root.join(key)` or a function taking `key`, since no call can change such a binding (ADR-381 D2, ADR-raw-sinks-1 D14).
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 1.6G, / 11G free, no new cache entry over 100 MB)
Reviewed: 405a7594b55658b7033c9d33e7f43e12b7de5fb535e1c621ddbba7576be1f174
Pushed: local 7f657f7f1fa994a98a553f2703c895c810c28c9a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
