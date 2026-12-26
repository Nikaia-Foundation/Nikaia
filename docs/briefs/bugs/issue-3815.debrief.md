1. **Cost:** Four build cycles with `lower-std`, plus three rounds of pre-push, clippy and test filters. Two of those cycles were extra: `nikaia fmt` reformatted all of `emit_core_calls.nika`, and `h.xs[1] += 2` had a second cause that I only saw after a build.
2. **Looked up:** `emit_expr_narrowed` and its flag bits, `check_narrow.nika`, `EmitOut`, and for the hasher defect `emit_seeds.nika` and `emit_stmt_fills_open`. I also looked for a ruling on moving a field out of a proved `T?`; a grep of ADR-382 showed none.
3. **Checks:** Probe matrix on the old and new binaries, pre-push and clippy on each of the three fix commits, test filters, and the known-defect run. Wasted: the first clippy runs piped through `head`, which could have hidden errors, so I ran clippy again at the end. The extra build and `lower-std` to confirm the fixpoint changed nothing.
4. **One change:** Have `builder.md` say to run each neighbour probe again with its first failure removed, before building. The compound write's second cause was hidden behind the first.
5. **Issue lacked:**
   - `wrong I7`: the suspected proven-read path in `emit_core_reads.nika` was not the cause; `emit_expr_narrowed` in `emit_expr.nika` was.
   - `broke I7`: it named only the proven index, while a cut, an unproved index, a lent argument, a map key and a method result failed from the same cause.
   - `knowledge: Lowering | emit_expr_narrowed edits text already in the buffer (it takes back a "&" or "Some("), so a lost "&" near a proved T? is looked for there first.`
6. **Traps:**
   - Fact: Lowering | `EmitOut::postfix_at` marks where a field read, index or call begins, and code that takes back a `&` before a base must ask `begins_a_postfix()` first.
   - Fact: Lowering | `check_core_expr` run a second time on the same node overwrites its `narrowed_reads` bits, so call `check_narrow_written_through` again after re-reading a write target.
   - Fact: Lowering | `emit_stmt_written` sets `walk.open_fills` for each statement, and since 0e7f58ae it adds to the outer set instead of replacing it.
   - Fact: Core | `nikaia fmt` on `emit_core_calls.nika` rewrites about 1,400 lines (2026-12-24, on 24e9c06e80), so make a small edit there by hand and leave fmt's diff out.
7. Fact: none
