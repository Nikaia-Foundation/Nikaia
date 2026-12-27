1. **Most time:** waiting. The `lower-std` and build cycle plus the filtered test runs took most of the wall clock. Few turns went to the fix, since the issue named the function and that was the cause. The red `process_inherit` cost a few turns to rule out on both binaries.
2. **Looked up:** `Ty::is_seen` and `unseen` in `ty.nika`, and `stamped_type` in `check_places.nika` (it stamps an option inside the option, #2334). I also had to find where a typed `let` sets `bound = want` (`check_core_stmt.nika`, about line 1951). The brief could have named the helper `stamped_type`.
3. **Checks:**
   - Ran: the probe on HEAD, fails-before via `check` on a scratch copy, one cycle plus a fixpoint build, the new test with `--both-settings`, five `--filter` runs (105 tests), `nikaia fmt` on scratch copies, and pre-push.
   - Wasted:
     - `--bless`, which wrote no `.stderr` for a refusal test, so I wrote it with `nikaia check` instead.
     - The old-binary run of `process_inherit`, which failed on a cargo/rustc setup error and settled nothing.
4. **One change:** builder.md should say how to record a new `.stderr` (`nikaia check tests/NAME.nika > tests/NAME.stderr 2>&1`, run from `tests/compiler`), since `--bless` does not create one.
5. **What the issue lacked:**
   - complete (it had the probe, the suspected file and function, which held, and the decision in its comment).
   - `knowledge: Probes | a typed local's type is set at check_core_stmt.nika's bound = want, and a value's lock stamp is kept with stamped_type(want), which puts the stamp inside an option.`
6. **Traps for the next builder:**
   - Fact: Core | `nikaia test --bless` does not create a missing `.stderr` for a refusal test; write it with `nikaia check tests/NAME.nika > tests/NAME.stderr 2>&1` from `tests/compiler`.
   - Fact: Core | pre-push's expectations step can go red on `process_inherit` when its child's stdout and stderr interleave (`888 stderr=err`); one run alone settles it (passed twice on 2026-12-12, run after c7ae9257).
   - Fact: Core | `$NIKAIA_OLD test` of a process test can fail with "failed to run `rustc` to learn about target-specific information", so it cannot show fails-before; run the check on `target/fast` before the build instead.
7. Fact: none
