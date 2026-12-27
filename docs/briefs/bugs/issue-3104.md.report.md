Result: done
Files: crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/emit_state.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered/emit_state.rs tests/compiler/tests/a_par_iter_fold_of_failing_elements_keeps_every_failure.nika tests/compiler/tests/a_par_iter_fold_of_failing_elements_keeps_every_failure.stdout
Commit: A par_iter fold over failing elements folds each element's Result
Body: probe `urls.par_iter().map(fn(u) { size(u) }).fold(fn() { 0 }, fn(sum, n) { sum + n }, fn(a, b) { a + b })` with a `size` that sleeps and throws drew "`fold` can't be used yet on a sequence whose elements can fail" at 0727156ad; the same happened when the map fails without pausing. Cause traced: `emit_call_failing_through` (emit_core_calls.nika) refuses every end of a walk of failing elements that it does not list, and a `par_iter` walk (`kept_failure_ends`) is kept out of the `emit_call_failing_shunt` ends. Fix: that fold passes, and the new `EmitWalk.kept_fold` makes `emit_core_args` wrap its three lambdas (`emit_kept_fold_open`/`_close`), so init makes `Ok`, step and merge fold values and join each later failure to the first in input order (`error::Joined`, as `par::kept_failures` does). This is ADR-async-v7 D26 (every failure kept) with D29 (a pausing map then fold). Now prints 6; the test shows paused and computed folds, each with two failures thrown first-and-secondary.
Fixes: #3104
Tests: new a_par_iter_fold_of_failing_elements_keeps_every_failure failed on $NIKAIA_OLD (the same refusal) and passes at --both-settings; `nikaia test --both-settings --filter par_` 31 passed; lower-std fixpoint stable (same lowered diff after the second build); cargo fmt --all and clippy -D warnings clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `par_iter` fold whose map can fail (pausing or not) now lowers: every element runs; where none failed the fold's value comes back, otherwise the first failure in input order is thrown with the later ones as its secondary list (ADR-async-v7 D26, D29).
Issue: wrong I7: the Found named emit_core_calls.nika line 3982 and "the failing-sequence step table has no fold entry"; the refusal is in `emit_call_failing_through` (about line 6262), and `fold` is in the shunt table, which leaves out `par_iter` walks on purpose (D26 keeps every failure, so a stop-at-first shunt does not fit)
Friction: none
Disk freed: none (cache 2.7G, 9.4G free; no new entry over 100 MB)
Reviewed: 1641fc0e0ee1ea9a2ea783fadca4458fcbe1485e5b401153e5b470ccd2e7565e
Pushed: local e411ec54995e757bb109d10851647fdc9a98835c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
