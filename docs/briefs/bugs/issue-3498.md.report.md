Result: done
Files: crates/nikaia-compiler/src/emit_function_body.nika crates/nikaia-compiler/src/emit_ops.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/lowered/emit_core_places.rs crates/nikaia-compiler/src/lowered/emit_function_body.rs crates/nikaia-compiler/src/lowered/emit_keeps.rs crates/nikaia-compiler/src/lowered/emit_ops.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs tests/compiler/tests/throws_tail_that_leaves_on_every_path.nika tests/compiler/tests/throws_tail_that_leaves_on_every_path.stdout tests/compiler/tests/throws_tail_that_leaves_on_every_path.stderr
Commit: A throws function's tail that leaves on every path is not wrapped in Ok, and a ?? whose fallback leaves comes to a value
Body: Probe on HEAD 08fbf15eb: `fn f(x: i64?) -> String throws { match x { null => { eprintln("none"); return String() }, c => return f"{c}" } }` printed `1` and `warning: Unreachable call. --> 2:2`; lowered `Ok(match x { ... return Ok(..) ... })`. Traced: the `wrap` condition in emit_function_body.nika excluded a throw, a forever loop and a never call, not a tail `match`/block whose every path leaves; it now also skips a `Stmt::Expr` that `never_a_value` (emit_ops.nika) says leaves, as the either-text wrappers already did (#696). A block tail `{ return x }` warned too and is fixed with it. A tail `if` stays wrapped: it hands the tail to its branches, whose `return`s are written as bare values inside the `Ok(..)`. Eight lowered compiler files change only by losing such `Ok(match ..)` wrappers; the fixpoint lower-std gives the same digest twice. Second defect, same predicate: `never_a_value` fell back on `jumps_at_the_end`, which calls `a ?? return` a jump, so a unit `throws` function ending in `match x { null => return, c => g(c) ?? return }` lost its `Ok(())` (NK1343 mismatched types `()`); its fallback is now `jumps`, since a `??` comes to a value when its left side has one.
Fixes: #3498
Tests: new tests/compiler/tests/throws_tail_that_leaves_on_every_path (empty .stderr pins no warning) failed on $NIKAIA_OLD (08fbf15eb): three `Unreachable call` warnings and NK1343 at the `??` tail; green after the fix (also `if`/else tail, mixed-arm match); probes of the issue give `1` and no warning; clippy, cargo fmt, pre-push green incl. expectations (903 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `throws` function ending in a `match` or a block that returns on every path no longer draws rustc's "Unreachable call" warning, and one ending in a `match` with a `?? return` arm no longer fails to compile.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 2.0G, / 3.9G free, no new entry over 100 MB)
Reviewed: 5705f0c90f42f8b21fd5c0863d77a35d3cf07c93b708d9f50a5f092d339d0a8e
Pushed: local 268532ae357db6219ccc2e530c64529afd393bf3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
