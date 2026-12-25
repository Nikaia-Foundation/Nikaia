Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_numbers4.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_numbers4.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_xor.rs tests/compiler/tests/a_number_in_a_list_past_its_type_is_refused.nika tests/compiler/tests/a_number_in_a_list_past_its_type_is_refused.stderr tests/compiler/tests/a_walks_open_number_is_asked_by_a_list_and_a_for.nika tests/compiler/tests/a_walks_open_number_is_asked_by_a_list_and_a_for.stdout
Commit: check: an annotated collect, a for over a walk and a written-out list ask an open number for its type
Body: Three uses did not reach the open number they use (ADR-285 D2, D34), so a literal past an i32 stayed an i64 and rustc refused the program: `let v: Vec[u64] = xs.iter().map(..).collect()` and `let v: Vec[u64] = [n]` (`elements_asked`, check_numbers4.nika), and the binding of a `for` over a walk (`check_core_stmt_for`). The `for`'s binding now also takes a number's methods, which was NK1245. sv_xor.rs now writes the i64 rustc inferred before. No Rust written by hand.
Part: #4949
Tests: see the run's report
Gate: green
Changelog: Fixed: a number literal takes its type through a collected list and a `for` over a walk | With `xs = [3000000000]`, `let v: Vec[u64] = xs.iter().map(fn(x) { x }).collect()`, `for y in xs.iter().map(...) { total += y }` with a `u64` total, and `let v: Vec[u64] = [n]` no longer end in an internal compiler error.
Reviewed: ab8495a3f0f134bac5666ceee92f537ca83a14e6161e58719a5536c0edad0be3
Pushed: local 5d6bd1426a53f5425ed6d41163e4685c879d7e0e
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
