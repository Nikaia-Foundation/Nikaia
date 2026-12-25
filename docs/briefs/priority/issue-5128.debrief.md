1. **Most time:** two full `lower-std` and build cycles (3m18 for the first `lower-std`, 4m11 for its build), plus about 10 minutes lost to a `pgrep -f` wait that never ended. By turns, it was reading `buffers.nika`, `views.nika` and `emit_function.nika` to find the second half of the cause.
2. **Looked up:** where a parameter's `'a`/`'k` is chosen (`emit_function.nika`, `stores`), who computes `stores` (`places_of` in `views.nika`), and that its `own_buffer` closure ends in `ledger_columns.nika`.
3. **Checks:** a matrix of about 55 probes, 3 new tests on the old and new binary, 10 `tests/compiler` filters, 307 `it` tests, clippy, pre-push. Wasted: the `it` and clippy run done twice, then a third time because my grep and `head` hid the verdict; `--lib` of `nikaia-compiler` (0 tests); one cycle on a line the compiler refused (NK2105).
4. **One change:** `builder.md`'s cycle should stop when the first `lower-std` refuses; as written it goes on to build and lower again.
5. **Issue:**
   - `rules-gap`: it named only the `let` + `push` shape; the same cause also broke `return name`, a struct field, a map key, a method callee and a local argument.
   - `knowledge: Lowering and lower-std | A view kept in a parameter's place gets its lifetime from the contract's stores (places_of in views.nika), which skips a let whose value own_buffer calls a buffer.`
6. **Traps:**
   - Fact: Core | A wait loop `while pgrep -f "TEXT"` matches its own shell and never ends; wait for the background task's notification instead.
   - Fact: Core | Judge `cargo test` and clippy by exit code and `^test result:`; a grep for `test result` also matches `result_source::` tests, and `head` then cuts the summary.
   - Fact: Lowering and lower-std | `x.field ?? ""` on an optional text field moves it (NK2105 at a later use); pass it to a helper taking `ref String?`.
7. **Next builder:**
   - Fact: Keeps and mixed text | Key files: `buffers.nika` (`made_here`, `let_statement`, `decide_source`), `tether.nika` (`a_mixed_call`), `views.nika` (`places_of`), `emit_stmt.nika` (`put_either`), `emit_function.nika` (`'k: 'a`).
   - Fact: Keeps and mixed text | Touched tests are `nikaia test --project tests/compiler --filter keep|kept|view|text_|lent`: 322, 179, 463, 340 and 222 passed, 2026-12-25, commit 4844707552.
