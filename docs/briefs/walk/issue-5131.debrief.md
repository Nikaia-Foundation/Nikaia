1. **Cost:** about eight build and test cycles. Two did nothing because `lower-std` refused a line and my script carried on with the old binary; one was cut off; one went to an unproved index. The first real cycle also broke the compiler's own code (88 rustc errors), because moves such as `names.push(part ?? "")` were read as views.
2. **Looked up:** how a buffer goes from `made_here` through `decide_source` to `emit_stmt_kept`; that `??` over an owned `String?` always lowers to owned text; that `contract.mixed` marks a result that may be the argument's own.
3. **Checks:** about 55 probes, `tests/compiler` filters, 157 `it` tests, clippy, pre-push, `unproved`. Wasted: one full test round on the old binary, and clippy and pre-push repeated after the index fix. The `view` and `text` filters found two real regressions.
4. **One change:** `builder.md`'s cycle should stop at the first `lower-std` refusal, and its list before a commit should include `scripts/unproved.nika -- --check`.
5. **Issue:**
   - `rules-gap`: it did not say which neighbouring shapes already fail for a plain `String` (move into a list after a view, `remove`, `mixed` results), so I had to separate them.
   - `knowledge: Lowering and lower-std | A `String?` result listed as `mixed` in the ledger may be the argument's own text, so the keep plan must not count it as a buffer made here.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A new buffer kind in `buffers.nika` must also be known to `is_the_buffer`, or a move of it is read as a view and the compiler's own files stop compiling.`
   - `Fact: Core | Run `nikaia run scripts/unproved.nika -- --check` before committing a compiler `.nika`; one unproved index turns the lane red, and `xs.last() ?? return` needs none.`
   - `Fact: Lowering and lower-std | Stop a cycle script when the first `lower-std` refuses, since the build and tests after it run the old compiler and look like results.`
7. **Work area (keep plan):**
   - `Fact: Keeps and buffers | Key files: `tether.nika` (`a_call_buffer`), `buffers.nika` (`made_here`, `is_the_buffer`, `decide_source`), `emit_stmt.nika` (`emit_stmt_kept`, `emit_stmt_reput`).`
   - `Fact: Keeps and buffers | Test with `nikaia test --both-settings --project tests/compiler --filter` keep, view, text: 321, 462 and 404 passed (2026-12-25, 594de4eec6).`
   - `Fact: Keeps and buffers | Compiler unproved checks: index 972, overflow 968, division 3 (2026-12-25, 594de4eec6).`
