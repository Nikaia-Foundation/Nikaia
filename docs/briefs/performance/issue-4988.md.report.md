Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_numbers3.nika crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_numbers3.rs crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered/fixed.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_bv_eval.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_elim.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_nl.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_sat.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_xor.rs crates/nikaia-compiler/src/lowered/project_git.rs crates/nikaia-compiler/src/lowered/specbook.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/grammar_ascii.rs crates/nikaia-std/src/runtime/lowered/hash.rs crates/nikaia-std/src/runtime/lowered/restart_policy.rs crates/nikaia-std/src/runtime/lowered/table.rs tests/compiler/tests/known/a_loop_between_literals_has_the_type_its_number_got.nika tests/compiler/tests/known/a_loop_between_literals_has_the_type_its_number_got.stdout tests/compiler/tests/a_loop_between_literals_has_the_type_its_number_got.nika tests/compiler/tests/a_loop_between_literals_has_the_type_its_number_got.stdout
Commit: A `for` between two literals is written with the type its number got
Body: The checker gives the loop's number a type (ADR-285 D1, D3), but nothing wrote it: no `let` stands there, so rustc guessed, and `count::of` or `index::at`, which take any integer, left it open. `open_literal_loops` (check_flow) marks such a loop and its range's literals carry the decided type; a literal below zero carries it too (`emit_expr`). A loop no use asks about stays bare.
Fixes: #4988
Pushed: local 2273ddcb7f40c77974ac96ef425aeeed821fc864
Tests: the new test drew NK1343 at four places on `$NIKAIA_OLD` and passes now; `tests/compiler` filters a_short_copy, loop_, range, number, in_a_for, for_mut, kani green at both settings; `it` modules on loops, numbers, bounds, contracts and lowering green; lower-std at its fixpoint; clippy, fmt and pre-push green (1090 expectations)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `for` between two literals has its number's type | `for i in 0..<2 { let v = l.get(i) ?? continue }`, and an index by such a loop's number where the list's length is not known, were internal errors (NK1343); the range is now written with the type the number's uses decided.
Issue: complete
Comment: #4991 The commit "A `for` between two literals is written with the type its number got" (for #4988) fixes the cause here too: `for s in 0..<2 { println(l[s].len()); let s = l[s].len(); println(s) }` and `for s in -1..<2 { if s >= 0 { println(l[s].len()) } }` with `l: ref Vec[Vec[i64]]` a parameter drew NK1343 before and run now, both pinned in `a_loop_between_literals_has_the_type_its_number_got`. That run did not see this issue's own probe: run it, and close the issue if it passes.
Friction: none
Disk freed: none freed; target/nikaia-project-tests 4.2G, / 6.3G free
Reviewed: 216ff8e647f0c89d59efec0ffe0a4aae2989fc283e79fd26709090569651afad
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
