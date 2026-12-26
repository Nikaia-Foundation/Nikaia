1. **Most time:** the two build cycles: `lower-std`, build, `lower-std`, then a second build for the fixpoint. The edit itself took a few turns. One Python replace failed because the two sites are indented differently. Finding the cause took one `nikaia lower` and one grep for `for<'call>`.
2. **Looked up:** the text idioms (`find` returns a range with `.start`/`.end`, `before`/`after`, `.scalars`, `String.push(char)`). I tried them in a scratch probe. `scripts/probe.nika --file` refuses paths outside the repository, so I used `nikaia run` in the scratchpad instead.
3. **Checks run:** the issue's probe on HEAD, then `nikaia lower` to read the generated type. A fails-before run on `$NIKAIA_OLD`. The cycle, then a fixpoint build with a `cmp` of `lowered.rs`. Test filters `kept`, `code_` and `view_from_two` (the last matched nothing, so it was wasted). Clippy on `nikaia-compiler`, and pre-push. Re-running the red proof test on `$NIKAIA_OLD` was needed, to show it was red before my change.
4. **Brief change:** say that the cycle's printed `git status` cannot show whether the second `lower-std` changed anything, and give the `cmp` of `lowered.rs` before and after as the fixpoint check. That would save the guesswork and possibly one build.
5. **Issue:**
   - `wrong I5`: the probe no longer compiles as written. `ref String` on a parameter is now NK1261 (a comment says so), and `s.len()` on text is NK1383.
   - Otherwise complete: the suspected file was right.
6. **Traps:**
   - Fact: Lowering and lower-std | A kept fn type decides whether it borrows by finding `&` in the parameters' written Rust (`emit_core_types.nika`, kept-code branch). Nested `Kept<dyn for<'call> …>` types must be left out of that search (`lends_outside_kept`), or the outer type gets a shadowing `for<'call>`.
   - Fact: Probes | `scripts/probe.nika --file` takes only a path below the working directory; for a scratchpad file, run `target/fast/nikaia run F.nika` from the scratchpad instead.
   - Fact: Core | Text in Nikaia is cut by `find(..)` ranges (`.start`/`.end`) with `before(i)` and `after(i)`, and built up with `String.push(char)`.
7. Fact: none
