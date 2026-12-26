Result: done
Files: crates/nikaia-compiler/src/emit_below.nika crates/nikaia-compiler/src/emit_grammar.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_below.rs crates/nikaia-compiler/src/lowered/emit_grammar.rs tests/compiler/tests/known/a_coalesce_fallback_fails_from_any_of_its_parts.nika tests/compiler/tests/known/a_coalesce_fallback_fails_from_any_of_its_parts.stdout tests/compiler/tests/a_coalesce_fallback_fails_from_any_of_its_parts.nika tests/compiler/tests/a_coalesce_fallback_fails_from_any_of_its_parts.stdout
Commit: A `??` fallback that can fail in any of its parts is written as a match
Body: `branch_can_fail` (emit_below.nika) had no arm for `if`, `match`, a cast, an f-string, a list, a struct literal, `with`, a tuple, a range, `select` and `unsafe`, nor for a `for`, `while` or `return` in a block, and read only bare expressions of a `catch` handler. A `??` with such a fallback was lowered into a closure whose `?` rustc refuses. It walks all of them now. An `async(race)` arm that is a failing `if` asked the same function and failed alike; it runs too. The grammar emitter's partial copy of the walk (`emit_action_can_fail`, `emit_action_value_can_fail`) is gone: an action asks `emit_block_can_fail`.
Fixes: #5418
Tests: the new test drew 18 NK1343 on the unfixed compiler and passes at both settings; 26 one-shape probes, all NK1343 before, give the right output; `nikaia test --filter` coalesce 55, fallback 71, race 64, select 5, action 25, async_group 18, throw 89, none failed; clippy, unproved --check, lower-std fixpoint and pre-push (expectations 1252) green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `??` fallback may fail anywhere inside it | `q ?? if c { fail(2) } else { 0 }`, and a fallback that calls something that can fail inside a `match`, a cast, an f-string, a list, a struct, a tuple or a loop, was an internal compiler error (NK1343); it now fails through the function. So does an `async(race)` arm that is an `if` with a failing call.
Issue: complete
Friction: none
Disk freed: 0; target/nikaia-project-tests 3.5G, / 16G free, one new entry over 100 MB (rlib/4f5e82b2..., 2188 MB)
Reviewed: a26bb1a41404ca657a84f0a8d113894f67c3e58f4eba48de57834a72698984f0
Pushed: local 3437f48aab80107e269d987c67073f59818dfaec
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
