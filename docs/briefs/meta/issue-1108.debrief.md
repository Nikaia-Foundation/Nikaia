1. **Most time:** waiting on two full cycles, two pre-push runs (about 7 to 9 minutes each) and the `it` runs. Second was the bracket-call defect, which was not in the issue. My wrong `--sysroot` for the split commit cost one more wait of over 6 minutes.
2. **Looked up:** that `panic` is `Callee::Opaque` in both analyses; where `.await` and `?` are written for `f[T](…)`; Part I 8.2 on `NK2104`; ADR-callable-v1 (#1042), which already covers `fs[0](2)`; that `spawn` is no longer a form.
3. **Checks:** the new and touched programs, `tests/language`, 204 + 42 `it` tests, clippy, the fixpoint and pre-push. Wasted: the `nikaia-compiler --lib` run (0 tests), the `spawn` probes, and the first pre-push as a gate, though it found the two red programs.
4. **One change:** for a change to `touch.nika` or `sync.nika`, have builder.md say to run every program with both `async` and `panic(` right after the first build. That would have shown the two red programs before the long checks.
5. **Issue lacked:**
   - `rules-gap`: it did not say that a known touch set also changes the `async` checks (`NK2127` goes away, `NK2104` can appear), so two existing programs had to change.
   - `rules-gap`: it did not say what a code parameter named `panic` does under the shared rule.
   - `knowledge: Lowering | A bracket call `f[T](…)` of a function that walks `T::fields` is lowered as a copy found through `facts.unrolled_calls`, keyed by the bracket's base node.`
6. **Traps:**
   - Fact: Core | A callee that stops being `Opaque` in `touch.nika` makes tasks checkable, so `NK2127` expectations vanish and real meetings become `NK2104`; run the `async` programs that call it.
   - Fact: Lowering | To split one working tree into two commits with lowered files, add a worktree at HEAD, copy in the first step's `.nika` files and run `lower-std --sysroot <absolute worktree>/crates` (not `crates/nikaia-std`) with the built binary.
7. **Next builder, same area:**
   - Fact: Build time and touch sets | `a_stop` and `callee_named` are in `calls.nika`, `reached_call` in `touch.nika`, `promise_of` and `pausing_call` in `sync.nika`, and the turn function in `comptime_tree.nika`.
   - Fact: Build time and touch sets | Check with `nikaia test --both-settings --project tests/compiler --filter a_comptime` (30 passed on 2026-12-23, the tree committed as 40a9189034) and the `it` modules `touch_sets::` and `build_time`.
