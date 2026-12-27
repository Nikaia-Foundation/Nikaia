Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_reads.nika crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_reads.rs tests/compiler/tests/compared_with_a_proved_optional.nika tests/compiler/tests/compared_with_a_proved_optional.stdout tests/compiler/tests/got_past_a_jump_in_a_choice.nika tests/compiler/tests/got_past_a_jump_in_a_choice.stdout
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: A name a choice reads past a jump is a reference, and a lent value beside a proved optional is compared as it is
Body: Two programs the checker took and rustc refused (NK1343), met in the solver's book. `let one = if c { a.get(k) ?? return } else { b.get(k) ?? return }` binds a reference, as either read alone does, but the checker did not know it, so `one.field ?? return` moved the option out (check_core_stmt_got_in_arms). And `a == b` of a lent `a: T` and `b: T?` past `b == null`, or a name a match arm binds out of a `get`, read `a` through `*` beside what is a reference below too (a_side_is_a_value).
Part: #3399
Changelog: An option field of a name bound by an `if` or `match` whose arms read past a jump, and a lent value compared with an optional proved set, compile
Tests: both new tests ok under both settings, both NK1343 on the unfixed compiler
Gate: green
Reviewed: 2491999693c2fd6e297a9c734ff135bd9289e9604dfaca542e1a9ac8dabdf175
Pushed: local dc34dcb5bb1b66f16ea66fc092edb8a9de7eca29
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
