Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/list_literal_walked_by_a_lambda_owns_its_text.nika tests/compiler/tests/list_literal_walked_by_a_lambda_owns_its_text.stdout
Commit: A list walked by a lambda or a for loop and handed by element to a fn whose tuple parameter holds String builds its text
Body: text_tiers.nika: a for binding (TierLocal.walked_list) and a one-parameter lambda passed to a method of a walked list (TierWalk.lambda_lists) remember that list; flow_args (elements_handed) demotes it when the element reaches a program fn's parameter that holds text, the closure twin of #2771's elements_by_name.
Fixes: #3004
Tests: issue probe prints 2; new test list_literal_walked_by_a_lambda_owns_its_text failed on the unfixed compiler (NK1102 x4) and passes --both-settings; --filter list_literal_ 9/10, the one red a_list_literal_takes_text_pushed_later fails the same way (NK1102 x3) on HEAD's binary e9d6d76e0d02, not this change; it text_tiers:: 56 ok; lower-std fixpoint clean
Gate: green
Deviation: none
Found: tests/compiler/tests/a_list_literal_takes_text_pushed_later.nika is red on develop HEAD (binary e9d6d76e0d02): `let mut files = [("x", d + "1")]; for n in 2..<4 { files.push((f"s{n}", d + "2")) }` gives NK1102 "push keeps it where a (String, String) whose parts are views is declared" at 7:30, also 10:30 (`names.push(f"s{n}")`) and 13:20 (`counted.insert(0, (f"zero{d}", 0))`); should print its .stdout (#1303, ADR-text-representation-v2 D4); cause unknown, suspected text_tiers.nika push/insert demotion
Needs: none
Changelog: A list literal walked by a lambda (`sort_by_key(fn(s) { first(s) })`, `iter().map(...)`) or a `for` loop, whose elements go to a function taking a tuple with `String`, now builds its text as owned instead of drawing NK1102 or a rustc mismatch
Issue: wrong I5: the issue says the `for` form works; on develop `for s in t { first(s) }` failed with rustc NK1343 (expected `(_, &'static _, _)`, found `&(_, &_, _)`); it is fixed and tested too
Friction: none
Reviewed: e3e6c97abeca1bfb3a89fb1c8e8a619331844111d94f2e43d4406ef87f097c1c
Pushed: local 7efe2c88adfa2c295cdf960c38ccc54d64452cf6
Disk freed: none; cache 2.4G, / 6.7G free, no new entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
