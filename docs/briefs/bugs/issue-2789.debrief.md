1. **What cost the most.** Each probe shape had a cause of its own: the missing `Some` wrap, the missing `Clone::clone` for an open number, the null-only binding, and later the mirror shape `first(2, null)`. I found the mirror only after the first fix was built, so it cost two extra lower-std/build cycles. The NK2302 false refusal of a separate loop in `check_arguments` cost one more cycle.
2. **What I looked up.** That `nullable_args`/`FactWrap::Constructor` in the checker drives the `Some(` wrap, not emit_core_args. That `bind()` lives in ty.nika and the first argument wins. That `copied_results` lives in check_core_call.nika and needs a known held type.
3. **Checks.** Useful: the probes a–i on the old and new binary, the lower-std cycle with its fixpoint md5, the related tests (generic/nullable/option) in both settings, clippy and pre-push. Wasted: one wider test run on the stale binary, started after I had extended the test, and a few runs of the old binary on a project file, which it refuses as not the entry point.
4. **One change.** Have builder.md ask for both argument orders (`f(null, x)` and `f(x, null)`) in the probe matrix, written before the first build.
5. **What the issue lacked.**
   - `wrong I7`: the suspected cause, emit_core_args.nika, was wrong. The emitter wraps correctly; the checker never recorded `nullable_args` for an argument at a type variable, and `bind()` kept T as `Nullable(Unknown)`.
   - `rules-gap`: the issue did not name the mirror shape `first(2, null)` (NK1245) or a non-number argument (`first(null, made())`, NK1342).
   - `knowledge: Lowering | `nikaia run FILE` refuses a file inside `tests/compiler/tests/` ("not the entry point"), so a test is run on an old binary from a scratch copy.`
6. **Traps for the next builder.**
   - `Fact: Core | A test file run with nikaia run from inside tests/compiler is refused as "not the entry point"; copy it to the scratchpad to run it on $NIKAIA_OLD.`
   - `Fact: Core | Set the scratchpad path variable in every Bash call: shell variables do not persist, and an unset $S makes cp write to /, where the sandbox refuses rm.`
   - `Fact: Lowering | In check_arguments.nika a second for-loop over expanded with ?? continue drew NK2302 (keeps given/world); folding the work into the existing viewed_vars while-loop passes.`
7. **Work area.**
   - `Fact: Checker generics | Nullable widening of a type variable spans ty.nika bind(), check_arguments.nika nullable_args (FactWrap::Constructor) and check_core_call.nika copied_results; all three changed together in commit 0e6fa7e6 (2026-12-01).`
   - `Fact: Checker generics | Open defect, seen 2026-12-01 at 0e6fa7e6 and on HEAD before it: second(x, made()) with x: String? lowers to &Some(__nikaia_held_0) and draws NK1343 "temporary value dropped while borrowed"; suspected cause emit_core_hold_viewed_arguments in emit_core_reads.nika.`
