1. **Most turns:** the first fix gave the for-bound `b` a view type, but the `lent` flag stayed false. So `h(b)` into a `ref Bytes?` broke: it worked before and now failed with NK1343, because `.as_deref()` was not written. Tracing how `lent_args` comes from `a_name_that_is_lent` through `emit_core_args` took about 12 turns. Before that, the build cycles and the probes with a `size` std does not have cost time too.
2. **Looked up:**
   - How a `??` with a made fallback goes into a slot (`check_core_ops_coalesce`, `slot_fallbacks`).
   - That a match-bound option is already typed as a view and marked `lent`.
   - That `view_of_type` maps `Nullable(T)` to `Nullable(view T)`.
   - That `ref String?` is redundant (NK1261).
   - That `ref (A, B)` does not parse as a parameter type.
3. **Checks:**
   - Run: probe matrix on the old and new binary, two lower-std/build cycles, the new test with `--both-settings` (and on the old binary), 8 test filters (68 passed), `cargo fmt`, `clippy --all-targets`, `pre-push`.
   - Wasted: the first probe batch, where every probe drew NK1117 for `size`, and one build cycle that only showed the h1 regression.
   - Clippy found nothing, as expected for lowered output.
4. **Change to save the most:** builder.md should say that a new binding typed as a view must also get the matching `lent` flag and facts (as `CheckLocal.lent` does for a match binding). Otherwise the emitter's argument openers do not fire.
5. **What the issue lacked:**
   - broke I5: the probe calls `size`, which std lacks (NK1117), so it does not run today as written.
   - broke I7: no cause was given. The traced cause is `check_core_stmt_for`, where only a `Ty::Named` element becomes a view.
   - rules-gap: the issue did not name the working sibling shapes to copy from (a match-bound `b`, a `ref Bytes?` parameter).
6. Facts:
   - Fact: Lowering | A `for` or `match` binding typed `ref T?` lowers to `&Option<T>`, but a `ref T?` parameter lowers to `Option<&T>`. The binding is opened at a call only when its `CheckLocal.lent` is set (`check_references`, `a_lent_nullable`).
   - Fact: Core | `nikaia run tests/compiler/tests/X.nika` refuses because the file is not the project's entry point. Copy it to `<scratch>/d/main.nika` to run it on `$NIKAIA_OLD`.
7. Fact: none
