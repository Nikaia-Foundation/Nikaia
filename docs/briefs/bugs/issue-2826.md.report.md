Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/cexport.rs crates/nikaia-std/src/compiler/lowered/project_features.rs tests/compiler/tests/a_list_started_from_a_literal_is_not_empty_at_the_call.nika tests/compiler/tests/a_list_started_from_a_literal_is_not_empty_at_the_call.stdout tests/compiler/tests/a_list_started_from_a_literal_is_not_empty_at_the_call.bounds tests/compiler/tests/a_list_not_empty_is_derived.nika tests/compiler/tests/a_list_not_empty_is_derived.bounds tests/compiler/tests/prove_the_values_a_call_returns_bound_a_read.bounds
Commit: A list a callee returns started from a literal and only pushed to is not empty at the call, as a returned list and as a struct's list field (--bounds)
Body: found returns get a `filled` measure set (`len() >= 1` proved at every return, in an unguarded walk where the measuring walk took parameters at zero or more), stated unguarded at the call; a `for` over a range that may run no turn now keeps what held of its pushed lists' lengths where it was reached (`len >= reached`), and a struct literal field given a name is as long as that name (`S { xs: xs }`). Four more reads of std are proved now (lowered cexport.rs, project_features.rs: `crossing`/`core` read inside), and two tests' reads turn proved (a_list_not_empty_is_derived line 24, prove_the_values_a_call_returns_bound_a_read line 49), both sound by their callees.
Fixes: #2826
Pushed: local 69e21888d56386c5ff94d0d10cc3e648d4e64ffc
Tests: new a_list_started_from_a_literal_is_not_empty_at_the_call (fails on unfixed 840fd710e: all four reads checked; now 3 proved, the may-be-empty callee's read checked); nikaia test --both-settings of it, a_list_not_empty_is_derived, prove_the_values_a_call_returns_bound_a_read, a_returned_list_lengths_are_found_facts: 4 ok; every tests/compiler/tests/*.bounds compared to check --bounds: only the two updated differ; lower-std fixpoint clean; cargo fmt, clippy, pre-push
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A list a function returns that starts from a literal and is only pushed to, by a loop or not, is known not empty at the call: `--bounds` proves `xs[0]` of it, and of such a list field of a returned struct (#2826).
Issue: wrong I7: without the loop the caller's read was checked too (`return [0, 1]` drew a checked `s[0]` on 840fd710e): returned-length facts only related lengths to parameters, and a struct field given a name (`S { xs: xs }`) held nothing of its length
Owner: none
Comment: none
Friction: none
Disk freed: none (cache target/nikaia-project-tests 2.0G at its limit, / 11G free; no new cache entry over 100 MB)
Reviewed: f0d3309ae373c4ff044332c94c098bcb1ffc89428d2419f859eaabdb605b1913
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
