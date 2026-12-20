1. **Most time:** waiting. The `lower-std` and build cycle and `pre-push` (931 tests in the expectations step) used most of the wall time. My only wasted step was `nikaia fmt` on the whole `emit_core_flow.nika`. It rewrapped about 560 lines, so I had to restore the file and apply my two hunks again.
2. **Looked up:** I had to find where the emitter writes the task wrapper (`emit_core_flow.nika`, the `__nikaia_task` push). I also checked by hand that stable rustc 1.97 accepts `#[allow(..)]` on a block's tail expression. The issue said "cause unknown", so the brief could not have given either.
3. **Checks:** I ran the probe, the lowered `.rs` of the probe, a rustc scratch test of where the lint attribute can go, the cycle, the test on the new binary and on `$NIKAIA_OLD`, and `pre-push` with expectations. None was wasted. The expectations step is slow, but the rules ask for it when output is suppressed.
4. **One change:** builder.md could say that `tests/known/X` moves into `tests/` with `git mv` and needs no new `.stdout`/`.stderr`. It could also warn that `nikaia fmt` on some compiler files still rewraps the whole file, and how to keep only your own hunks.
5. **What the issue lacked:**
   - `knowledge: Lowering and lower-std | A failing task body is wrapped as `let __nikaia_task = BODY; Ok(..)` in emit_core_flow.nika, so any rustc lint on that wrap comes back as a Nikaia warning at the task's start site.`
   - Apart from that it was complete. The Found's guess, a rustc warning mapped back, turned out right.
6. **Trap:**
   - `Fact: Core | emit_core_flow.nika is not yet in `nikaia fmt`'s style (fmt rewraps about 560 lines), so format only your own hunks on a scratch copy and diff it against HEAD's copy formatted the same way.`
   - `Fact: Lowering and lower-std | Stable rustc accepts a lint attribute such as `#[allow(unreachable_code)]` on a block's tail expression, so an emitted wrap can silence one lint without `stmt_expr_attributes`.`
7. `Fact: none` (no topic section named or used).
