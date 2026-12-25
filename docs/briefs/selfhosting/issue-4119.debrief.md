1. **Most cost:** the lower-std/build cycle, about 10 minutes of waiting. After that, a second `--filter impl` run just to see which test failed, because the first run's grep dropped the failure body.
2. **Looked up:** where impl brackets are checked: `traits.nika` `generic_trait_refusals`, the `Item::Impl` arm. Also the fields of `Type` and `Code` in `ast.nika`, `check_refusal` in `check_state.nika`, and the known-defect conventions in `tests/compiler/tests/known/README.md`. The brief could have named `traits.nika` and the README rule that an expected path is written as `tests/NAME.nika`.
3. **Checks run:** the probe on `$NIKAIA_OLD`, the cycle, two probes on the new binary, `test --known`, `--filter impl` (run twice; the second was avoidable), `pre-push` with the expectations step, and clippy on `nikaia-compiler` only. Nothing else was wasted.
4. **One change:** builder.md should say how to show a failing test's body: `nikaia test ... 2>&1 | grep -v '... ok'`, not a grep for `FAIL`.
5. **What the issue lacked:**
   - `knowledge: Core | an NK1403-style check of an impl's head goes in traits.nika generic_trait_refusals, Item::Impl arm, beside bounds_counted.`
   - `rules-gap: the issue did not say the new refusal also fires on an existing test (an_impl_argument_no_bracket_declares_is_refused), which needed a re-record.`
   - Otherwise complete: the probe reproduced, and the decision comment named the code and the ADR.
6. **Traps:**
   - Fact: Core | `git restore --staged .` before `commit.nika` unstages every agent's staged files; unstage only your own paths by name.
   - Fact: Probes | A known-defect `.stderr` is made by checking a scratch copy and rewriting `--> NAME.nika` to `--> tests/NAME.nika`, since the test lives in `tests/` once moved.
7. Fact: none
