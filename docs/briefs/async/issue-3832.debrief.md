1. **Most cost:** first, the fmt drift on HEAD. `nikaia fmt` rewrote whole files that were already off-format on HEAD (819 lines in check_core_stmt.nika), so I had to pull my hunks out by hand. Second, the loop-catch envelope defect: it needed its own cause search, plus one more rebuild because my first fix also opened std's plain `io::IoError`. Third, the full `it` run hit the one-hour background limit.
2. **Looked up:** ADR-iterator-v2 D3/D9, ADR-loop-failure-v2 D8 (resumable arms, NK2707), how `Ty::Seq.resumes` gets filled (`check_core_stmt_declared_walk`), `error_kind` vs `declared_errors`, and the `impl_word` precedent commit 790b1773a. A brief could have named the last three as file:function.
3. **Checks run:** three lower-std/build cycles, the new tests on both settings, a fails-before run on `$NIKAIA_OLD`, the related filters (catch, resum, lines, walk, iterator), an `it` subset, clippy, pre-push.
   - **Wasted:** the full `it` run (cut off after one hour, no result), and the step-1 pre-push, which showed a lone defect commit cannot pass the `lowered.rs` digest.
4. **Change that would save the most:** builder.md should say that a defect fix sharing regenerated `lowered.rs`/`nikaia.proofs` with the feature cannot be its own commit unless it gets its own lower-std cycle, and should say which choice is wanted.
5. **What the issue lacked:**
   - `broke I5`: the probe does not compile apart from the gap (`throws Hiccup`, a struct-literal `for` head, a `catch X {} catch Y {}` chain).
   - `rules-gap`: the issue did not say that a loop over a program-error iterator was already NK1343 without `resumes`.
   - `knowledge: Lowering | a program's error crosses a step in the Thrown envelope, std's errors cross plain.`
6. Traps for the next builder:
   - `Fact: Core | nikaia fmt on a compiler .nika can rewrite the whole file because HEAD is not fmt-clean; run it on a scratch copy and lift only your own hunks.`
   - `Fact: Core | the full cargo test --test it run takes over an hour here; give it timeout 7200000, or run only the touched modules.`
   - `Fact: Lowering | a defect fix and a feature that both change lowered files cannot be split into separate commits without a lower-std cycle per commit, because the lowered.rs digest expectation goes red.`
   - `Fact: Syntax | a.b?.c.clone() is NK1125; write a?.c?.clone() ?? fallback.`
7. `Fact: none`
