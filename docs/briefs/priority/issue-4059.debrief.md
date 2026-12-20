1. **Most time:** waiting on three build cycles of about 10 minutes each. One cycle went only to undoing `nikaia fmt`, which re-indented lines in `check_facts`, `ty` and `emit_expr` that were not mine. Finding the right analogues in a codebase of 281 files also cost about 15 turns.
2. **Looked up that the brief could have handed me:**
   - `FnContract.copies_whole` with `keeps_copies_whole` (`keeps.nika`): the exact model for a per-function fact with a warning at the caller.
   - `emit_arg_lent_text_bytes` (#2385): the emitter's model for replacing a lent argument.
   - The block hook `a_text_without_room` in `check_core_stmt.nika`, and the flow from `CheckFacts` to the emitter.
   - That `NK1350` already warns `let p = x[a..<b].clone()` when `p` is only read.
3. **Checks run:** probes on the old binary, `lower-std` with the old binary for refusals (cheap, caught three slips), build plus fixpoint, the six filtered tests, the fails-before run on `$NIKAIA_OLD`, `pre-push` including `expectations`, clippy on `nikaia-compiler`, and callgrind on the probe. **Wasted:** the fmt-then-revert cycle.
4. **Change that would save the most:** builder-facts *Core* should say that `nikaia fmt` still rewrites continuation indents in some compiler files on HEAD, so keep only your hunks (diff, filter, `git apply`) and never fmt a file you only touch in a few lines.
5. **What the issue lacked:**
   - rules-gap: it did not say that `NK1350` already covers the `.clone()` form, which forces a choice between two warnings.
   - rules-gap: it said "recorded in the ledger as keeps" without saying whether the fact is spelled into the ledger file (`copies_whole` is not).
   - knowledge: Ledger and bounds proofs | read-only `Vec[T]` parameters are already lowered to `&[T]`, so item 4 needed no signature change.
6. **Traps for the next builder:**
   - Fact: Core | an emitted function whose every call becomes inline Rust draws rustc's "Function `f` is never used" as a Nikaia warning; mark it `#[allow(dead_code)]` in `emit_function.nika`.
   - Fact: Core | `nikaia_std::index::get(&v, a..b)` does not accept a `Range<i64>` built from variables; slice with `&(v)[a as usize..b as usize]`, and give an empty `&[]` branch the type `&[_]`.
   - Fact: Core | `match x ?? return false { … }` does not parse; bind the value with a `let` first.
7. **For the next builder in this area (views / copies):**
   - Fact: Views and copies | key files: `crates/nikaia-compiler/src/copy_run.nika` (the fact, the site decision and `emit_run_view`), `CheckFacts.run_views`, and the hook in `emit_expr`.
   - Fact: Views and copies | measure with a project at `opt-level = 3` and `codegen-units = 1`, `nikaia build`, then `valgrind --tool=callgrind BIN`. The million-copy probe gave 549,449,044 Ir at 86433b858 and 73,444,290 Ir at 3a9097f1 (2026-12-18).

`copy_run.nika` changed on disk after my commit; I could not check whether that was `lower-std` or another agent.
