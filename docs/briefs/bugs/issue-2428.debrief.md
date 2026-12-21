1. **What cost the most:** the lambda check didn't fire on the issue probe, and two separate causes hid it. A lambda handed to a call is checked in `check_core_args_lambda`, not in `check_core_ops_closure`. And `check_visit_stmt` never walks into f-string holes, where the probe's lambda sits. Each cause cost a full build cycle of about 10 minutes before I found it.
2. **Looked up that the brief could have handed me:**
   - the lambda syntax `fn(x) { }`, the lack of `if let`, `Spanned(...)`, and that a multi-name `let` takes no type;
   - where the keep inference lives (`check_keep_marks.nika`, `keep_marks_body_keeps`);
   - where the checker sees lambdas (`check_core_ops`, `check_core_args`);
   - how facts reach the Finishing adapter (`crates/nikaia/src/check/mod.rs`).
3. **Checks:**
   - Ran: the build cycle three times, the probes, the two new tests, the old-binary run, the named tests, the `keep` and `lambda` filters (275 and 103 tests, all ok), clippy, pre-push, `--only expectations`, and the commit dry run.
   - Wasted: the first `--bless` attempt (`--bless` doesn't write `.stderr` for a refusal) and one build cycle before the hole walk was added.
4. **One change that would save the most:** builder.md should say that `check_visit_stmt` and `check_visit_blocks_within` skip f-string holes. A new walk adds `check_visit_has_holes` plus `holes_of`, as `buffers.nika` does.
5. **What the issue lacked:**
   - `rules-gap`: the probe puts the lambda inside an f-string hole, and the issue never says which checker paths the lambda takes (closure vs. argument, hole vs. statement).
   - `knowledge: Lowering | nikaia fmt of the current build reflows HEAD code into another form, so a run must commit only its own hunks.`
6. **Traps the next builder will meet:**
   - Fact: Core | `check_visit_stmt` and `check_visit_blocks_within` never walk into f-string holes; a check over expressions must also walk `holes_of(node)` where `check_visit_has_holes(node)` holds.
   - Fact: Core | A lambda handed as a call argument is typed in `check_core_args_lambda` (`check_core_args.nika`), not `check_core_ops_closure`; a lambda check needs both.
   - Fact: Core | `nikaia test --bless` writes only `.stdout`; for a refusal test, write `NAME.stderr` from `nikaia check tests/NAME.nika` run inside `tests/compiler`.
   - Fact: Core | `nikaia fmt` on a compiler `.nika` can reflow untouched HEAD code; undo it with the reverse of `diff fmt(HEAD) HEAD`, applied by `patch`.
7. Fact: none (no topic section named; the work was in the checker's keep marks).
