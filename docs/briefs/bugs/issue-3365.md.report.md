Result: done
Files: crates/nikaia-std/src/compiler/bounds_reasons.nika crates/nikaia-std/src/compiler/lowered/bounds_reasons.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_counter_reason_names_only_a_loop_that_raises_the_binding_the_site_reads.nika tests/compiler/tests/a_counter_reason_names_only_a_loop_that_raises_the_binding_the_site_reads.stdout tests/compiler/tests/a_counter_reason_names_only_a_loop_that_raises_the_binding_the_site_reads.bounds tests/compiler/tests/a_list_made_with_one_element_keeps_its_length_past_a_loop_left_by_break.bounds tests/compiler/tests/a_perfect_hash_table_build_keeps_its_proofs.bounds
Commit: Bounds reasons follow the binding the site reads, not a namesake
Body: Probe (ADR-361 D7) `pub fn pick(xs: ref Vec[i64], found: i64?) -> i64 { let at = found ?? -1; let mut s = 0; if at >= 0 { s = xs[at] }; for x in xs { let mut at = 0; while at < x { at += 1 } }; return s }` under `nikaia check --bounds` printed on HEAD 986b3638f, line 5: `xs[at] checked: a counter the loop on line 9 changes, ...`; it now prints `a value taken out of an optional with ??, ... (#3284)`, while line 10's `at += 1` keeps its counter reason. Traced cause: bounds_reasons.nika `binding_reason` and `lacks_in` matched the name in every block of the body. Fix: the site's node id is passed down (`from_binding` through `reason_of`, `binding_named`, `binding_lacks`, `value_lacks`). The new `scope_of` finds the binding the site reads: the last `let` before it on the path to the site, or a `for` around it. The walk covers only that binding's scope, ends at a later `let` of the name and at a `let` of it in a block that does not hold the site, skips other `for`s over the name, and treats a `let` inside a loop as not stepped by that loop. Two existing .bounds re-recorded, both now naming the actual binding: `v = var_of(q)` is a call, and `slot` is read off `for (at, f1, f2) in by_bucket[bucket]`. Before, both were read off a later `for v in zero` / `for slot in slots`.
Fixes: #3365
Tests: new test a_counter_reason_names_only_a_loop_that_raises_the_binding_the_site_reads (3 shapes: a namesake in a later loop, a counter rebound after the site, a site's own `let` inside a counter loop): FAILED on $NIKAIA_OLD, passes --both-settings on the new binary. check --bounds old vs new on all 167 .bounds tests: only the 2 re-recorded ones differ. The 9 test programs whose .stdout quotes reasons pass. `test --std --filter bounds` is ok. lower-std reached its fixpoint (second run unchanged). clippy and pre-push: see Gate.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Bounds report: the reason a check stayed now follows the binding the site reads, so it no longer names a loop that raises another variable of the same name.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 1.7G, / 9.7G free, no new entry over 100 MB)
Reviewed: 83a376162505455353961fa8cc18c2a74e9b3980995152f0f3a3d73b9a67bb11
Pushed: local 722aaadef639de6f6b63df7fafd91b2d9f73d374
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
