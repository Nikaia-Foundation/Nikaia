Result: done
Files: tests/compiler/tests/a_loop_elements_view_in_a_struct_literal_goes_into_a_local_list.nika tests/compiler/tests/a_loop_elements_view_in_a_struct_literal_goes_into_a_local_list.stdout
Commit: A struct literal holding a for element's view, pushed into a local list or nested in another literal, stores the view: a test pins it (ADR-views-v4 D5)
Body: Both Found shapes (`for w in words { out.push(E { v: w }) }` and `let h = H { item: F { v: w } }` then push, words = [make("abc"), make("def")]) print `def` / `abc` on every stored driver binary from 617425cfd (ledgers: regenerate for the tree under test, 11-28) to HEAD fb6860b08; they lower to `struct E<'a> { v: &'a str }` and `for w in words.iter() { out.push(E { v: w }) }` (D5's view). The fix landed between the #2425 run's D32 commit 4cd478955 (11-21, "A mut parameter may receive views of another lent text parameter, inferred") and 617425cfd; no binary of that range is kept and a bisect needs a second build tree, so the exact commit is not named (candidates by topic: 69ecbb1f0 "text tiers: a for walking an element of a nested literal list knows its source", 8ff97e970 "text tiers: a with over a copy ... keeps what its fields take"). Test added, no compiler change.
Fixes: #2479
Tests: new program test a_loop_elements_view_in_a_struct_literal_goes_into_a_local_list ok with --both-settings on $NIKAIA_OLD (fb6860b08); pre-push green; no fails-before run: no binary older than 617425cfd exists and the probe passes on all of them
Gate: green
Deviation: the fixing commit is named as a range (4cd478955..617425cfd), not one commit: no binary of that range is kept and bisecting needs a second target/
Found: none
Needs: none
Changelog: none
Issue: rules-gap: I13 asks a passing probe to name the fixing commit, but the driver keeps only the last few target/bins binaries and builders may not make a second target/, so a fix older than those binaries cannot be bisected
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 3.0G, / 8.8G free, no new entry over 100 MB)
Reviewed: b2d6bffd7c5f41bd4e4502c91ab06749fbbf5e365209197d584e7e2a86ab1657
Pushed: local 05a4c5dc755ffcdb437963b7939783ad66d7f941
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-28: auto-accepted (Result/Deviation as written)
