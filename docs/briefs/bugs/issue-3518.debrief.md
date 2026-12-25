1. **What cost the most.** Two things:
   - `nikaia fmt` reformatted three whole compiler files, because HEAD's files are not fmt-stable. Restoring them from `git show HEAD:` and reapplying my edits by script cost several turns.
   - My first fix missed free-call arguments. A lent position already fits in `the_compiler_writes_the_reference`, before `check_widened_slot` runs, so I needed one more build cycle. A third cycle added open-number lists.
2. **What I looked up that the brief could have given:**
   - Part I 2.3 widens only a whole value.
   - `Ty::fits` is covariant in type arguments.
   - `check_widened_slot` is the chokepoint for wrapping.
   - `expect_type` (with `expect_code`) is the fit check for each position.
   - Lent arguments pass through `check_references.nika`.
3. **Checks.**
   - Run: the probe matrix (a–f plus let, return, field, assign, method and free call) on the old and new binaries; two new tests with `--both-settings`; filters nullable/widen/option/_list/some (524 green); pre-push and `--only expectations`.
   - Wasted: one `lower-std` cycle with the incomplete argument fix, and one probe I misread (the "1 type error" came from test output, not the probe).
4. **The change that would save most:** builder-facts should say that `nikaia fmt` on `crates/nikaia-compiler/src/*.nika` can rewrite the whole file on HEAD. Hand-format the edits and rely on pre-push's fmt check instead.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the `??` let lowering in check_core_stmt. The cause is the checker accepting `Vec[Vec[C]]` for `Vec[Vec[C?]]`; with a typed `let` the probe prints 1.
   - `rules-gap`: no neighbouring probe. `n(xs)` with `xs: Vec[C]` and `ref Vec[C?]` shows the defect without `??` or nesting.
   - `knowledge: Lowering | Ty::fits lets Vec[T] fit Vec[T?] (covariant args plus nullable widening), but rustc only accepts it for literals, which are wrapped item by item.`
6. Fact: Core | `nikaia fmt` of a whole `crates/nikaia-compiler/src/check_*.nika` may rewrite the entire file even on HEAD; format your hunks by hand and let pre-push's fmt check judge.
   Fact: Lowering | An argument the callee lends is fitted in `the_compiler_writes_the_reference` (check_references.nika) before `check_widened_slot`, so a new refusal at the argument fit must also stop that path.
   Fact: Core | `nikaia run FILE` refuses a file under `tests/compiler/tests/`; copy it to the scratchpad to run it on `$NIKAIA_OLD`.
7. Fact: none (no topic section was named).
