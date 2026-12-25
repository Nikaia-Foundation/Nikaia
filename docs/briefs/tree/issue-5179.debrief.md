1. **Cost:** four build cycles of `buffers.nika`. The first misread which methods change their subject; the second showed that a turn-local view must not go into a keep; the last fixed a segfault that only the wide test program showed. Reading `buffers.nika` (7,500 lines) also took a lot.
2. **Looked up:** ADR-tether-v1 D9, D10, D23 and D27, Part I 6.6, the row for `NK2304`, the list placement in `check_core_stmt.nika` (ADR-327 D9, D18), and where the emitter gets its keep plans.
3. **Checks:** 16 `nikaia test` filters, the known defects, clippy, 127 `it` tests, valgrind and pre-push. Wasted: the filters overlap heavily, and `--lib buffers::` matched 0 tests.
4. **One change:** have builder.md ask for one wide program that combines all probe shapes right after the first green build. Each shape passed alone, and only the combination crashed.
5. **Issue:**
   - `rules-gap`: the Found gave two failing shapes but not the text form that works, which would have pointed straight at the buffers' plan.
   - knowledge: Lowering and lower-std | `buffers.nika` decides which `let`s go into a keep, and before #5179 it filed only text, bytes and structs holding text.
6. **Traps:**
   - Fact: Lowering and lower-std | Whether a method changes its subject is `FnContract.mutates`; `signature.mutable.contains("self")` was false for `Vec::push`.
   - Fact: Lowering and lower-std | A value put into a keep must be made outside the task's block and the loop's turn region (`emit_contracts_kept_outside`), or a view of it reads freed memory.
   - Fact: Probes | A segfault under `nikaia run` may be the built program, not the compiler: run `nikaia check` first, then `gdb` with `follow-fork-mode child`.
7. **Next builder (views and keeps):**
   - Fact: Views and keeps | Key files are `buffers.nika` (`decide_source`, `owner_roots`, `late_puts`), `emit_stmt.nika` (`emit_stmt_kept`, `emit_stmt_late_puts`) and `emit_contracts.nika`; `nikaia lower F.nika` shows each `__keep_frame.put`.
   - Fact: Views and keeps | `nikaia test --filter view` in `tests/compiler` ran 473 tests, all green (2026-12-25, tree of 97d491de68).
   - Fact: Views and keeps | Still NK1343 after 97d491de68 (2026-12-25): a value changed and viewed inside a nested block, a list viewed on one path and moved on another, and a struct of text views reassigned each turn.
