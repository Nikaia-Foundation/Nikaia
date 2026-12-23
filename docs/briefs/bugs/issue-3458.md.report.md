Result: done
Files: crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_flow.rs tests/compiler/tests/an_empty_list_walked_by_for_typed_by_a_declared_use.nika tests/compiler/tests/an_empty_list_walked_by_for_typed_by_a_declared_use.stdout
Commit: Type a walked empty list by its element's declared use
Body: Cause traced: a `for` over `let p = []` bound its element as an unknown type and the emitter wrote `let p = vec![];` untyped, so rustc could not infer through `num::value(x)`, a call or a `return`. Now `check_core_stmt_for` records the element binding (`CheckFlow::empty_elements`), and the first typed `let`, typed parameter or declared result that takes it (`check_core_stmt_an_empty_element_typed`, from `check_core_stmt_let`, `check_arguments` and `check_core_returns`) writes `Vec<T>` on the list's `let` through `number_lets` for a number or `bool` element, and marks a lending walk's binding as read out of its view (`copied_loop_bindings`, `let x = *x;`). The issue probe now runs (exit 0); before the fix it gave NK1343.
Fixes: #3458
Tests: new test an_empty_list_walked_by_for_typed_by_a_declared_use (typed let, `.iter()` walk, bool parameter, `u8` return) failed on the unfixed binary a1554c1b1 with NK1343 at all four shapes and is green with --both-settings, as are #3296's two an_empty_list_walked_by_for_* tests; pre-push green; --only expectations green (889); clippy clean; lower-std fixpoint holds
Gate: green
Deviation: none
Found: An empty list walked by `for` whose element is handed to a `ref String` parameter reaches rustc: `fn show(s: ref String) -> i64 {\n    s.len()\n}\n\nfn main() throws {\n    let p = []\n    for x in p {\n        println(f"{show(x)}")\n    }\n    println("ok")\n}` gives NK1343 "the size for values of type `str` cannot be known at compilation time"; by ADR-135 D2 it should run and print `ok`; suspected cause: `check_core_stmt_spelled_below` (check_core_stmt.nika) writes a type only for a number or a `bool`, so the list's `let` stays untyped and the `&str` view of the element leaves rustc inferring `str`; settle it by lowering the probe and reading `p`'s `let`
Needs: none
Changelog: An empty list walked by `for` takes its element type from the first typed `let`, parameter or result that uses the element (ADR-135 D2), instead of failing in rustc.
Issue: met I1-I13; the I7 cause (the checker types the element but nothing reaches rustc) held
Owner: none
Comment: none
Friction: `nikaia fmt` on check_arguments.nika and check_core_leaves.nika re-indents about 150 untouched lines on develop's own files (the bodies after multi-line `if` conditions) with HEAD's binary too, so I had to rebuild both files by hand from HEAD plus my hunks
Disk freed: none; target/nikaia-project-tests absent (no du figure), / 4.4G free of 252G (89% used), no new cache entry over 100 MB
Reviewed: cd8904222026f910bcfb5b6acee63f42105dab54d05856af9a5a53336391f0f8
Pushed: local a2656f0303bca8fb54a44974f4a04f759a654d0c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
