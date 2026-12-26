Result: done
Files: crates/nikaia-std/src/compiler/emit_core_reads.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/ast.rs crates/nikaia-std/src/compiler/lowered/emit_core_reads.rs tests/compiler/tests/an_element_or_a_coalesce_viewed_from_a_call_is_held.nika tests/compiler/tests/an_element_or_a_coalesce_viewed_from_a_call_is_held.stdout
Commit: A list element or a `??` viewed from a call's result is held for the statement
Body: Probe `fn main() throws { let got = gather().first() ?? ""; println(got) }` (gather builds a Vec[String]) gave NK1343 "temporary value dropped while borrowed" on HEAD 9eea8b9b8 and now prints x; `let words: Vec[String] = (cli::args().nth(1) ?? "").split(" ").collect()` (with `use std::cli`) gave the same and now prints 2 for "p q". Cause traced: emit_core_reads.nika `emit_core_hold_chain_base` (#559/#1894 hold rule) did not count first/last/get as viewing their receiver and did not walk into `Expr::Coalesce`; now it does, and holds the whole `??` where a view is cut from it and its value starts from a call or a concatenation (emit_core_made_at_base). Lowered tools change: ast.rs holds `NodeId::fresh()` before `.get()` (same behaviour).
Fixes: #2391
Pushed: local 8b94facd3a4486a60c4396c2d6a40a5d7856635e
Tests: new an_element_or_a_coalesce_viewed_from_a_call_is_held (first, last, get, `(maybe() ?? "").split`, `(cli::args().nth(9) ?? "a b c").split`) failed on $NIKAIA_OLD (9eea8b9b8) with NK1343 E0716 at all five lines, green --both-settings now; 63 tests matching held/hold/coalesce green --both-settings; lower-std fixpoint stable (lowered.rs identical after second build); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A view of a list element (`first`, `last`, `get`) or of a `??` taken from a call's result and kept in a `let` now compiles; it was an internal compiler error (rustc E0716).
Issue: broke I5: the second probe lacks `use std::cli` and stops at NK1117 as written; wrong I7: the cause is not a temporary under `??` in general but the emitter's hold rule (emit_core_reads.nika emit_core_hold_chain_base) knowing neither list element reads nor `??`
Owner: none
Comment: none
Friction: waiting on background cycles: `pgrep -f <task-id>` matches nothing, so a one-call wait needs a unique text of the command; one wait hit the 600 s tool limit
Disk freed: none (target/nikaia-project-tests 1.8G, 13G free on /, no new cache entry over 100 MB)
Reviewed: d768a92becdd13df6d9d2a97e44aeab359e56d43fdcf649bf66becc9fc320a65
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
