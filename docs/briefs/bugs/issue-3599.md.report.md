Result: done
Files: crates/nikaia-compiler/src/check_references.nika crates/nikaia-compiler/src/lowered/check_references.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_mixed_text_local_goes_into_a_nullable_text_parameter.nika tests/compiler/tests/a_mixed_text_local_goes_into_a_nullable_text_parameter.stdout tests/compiler/tests/known/a_mixed_text_local_goes_into_a_nullable_text_parameter.nika tests/compiler/tests/known/a_mixed_text_local_goes_into_a_nullable_text_parameter.stdout
Commit: A mixed-text local handed to a `String?` parameter goes inside its option
Body: Probe (HEAD c9482f99f) `fn made(w: String) -> String sync { return f"<{w}>" }` `fn marked(t: String?) -> bool sync { let s = t ?? return false; return s.starts_with("!") }` `fn read(w: String) -> bool { let t = if w.len() > 2 { made(w) } else { w }; return marked(t) }` gave NK1343 "no method named `as_deref` found for struct `EitherText<'_>`", and the same local handed to `cut(t: String?) -> String?` whose result is returned gave NK1343 "expected `Option<&str>`, found `&str`"; Part I 2.3 says a plain value where a `T?` is asked is wrapped in its option, so both should print (true/false, a/none). Cause traced: check_references.nika `the_compiler_writes_the_reference` lent a name holding `EitherText` (`an_either_name`, #1310) and returned before the `Some(` wrap a plain view gets (`check_widened_slot`), so `nullable_args` lacked it and the emitter opened the non-option with `.as_deref()`. Fix: that early return now also records `FactWrap::Constructor` when the slot is a `T?` and the value is not, giving `Some(&t)`. Checked too: a method `b.marked(t)`, a `ref String?` parameter, and a callee that keeps the `String?` all print right.
Fixes: #3599
Tests: known test committed first (Known defect commit) and failed on c9482f99f's binary with NK1343 as_deref; after the fix `nikaia test --known` moved it into tests/; `nikaia test --filter mixed` 34 passed, `--filter either` 27 passed; lower-std fixpoint stable (second lower-std changed nothing); pre-push green incl. expectations (941 tests); cargo check -p nikaia-compiler clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A name bound to both views and text of its own, handed to a `String?` parameter, is wrapped in its option instead of ending in an internal compiler error (NK1343).
Issue: wrong I7: the cause was not emit_core_args.nika `emit_arg_opening_plain` but check_references.nika `the_compiler_writes_the_reference`, which skipped the `Some(` wrap for a name holding `EitherText`; the Found's probe also lacked `cut`'s body (written "as above", i.e. only in #3405's report)
Friction: `nikaia fmt` from HEAD's binary rewrites about 155 lines of check_arguments.nika and 27 of check_core_args.nika (the indentation of a body under a multi-line `if` condition), so formatting a touched compiler file is no longer limited to your own lines, though pre-push's fmt check is green on the unformatted file; I kept HEAD's indentation
Disk freed: 0 MB (target/nikaia-project-tests 550M, 46G free, no new cache entry over 100 MB)
Reviewed: 686eb63048e8a21a10b7aaecb40753c33948cb56e61b6a923fd7033feda9fd66
Pushed: local d18fbd650d3f30a93a336b33d157a60c5f8d93d2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
