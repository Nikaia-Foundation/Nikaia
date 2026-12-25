1. **Most time:** four compile cycles of up to about 15 minutes. The last came late, when extending the copy test exposed a false NK2305 that needed a fact passed through to `view_changes.nika`.
2. **Had to look up:** ADR-387 D1/D2, the difference between `copied_views` and `copied_args`, where a copy is decided (`a_view_copied_out`), and how facts reach the views pass.
3. **Checks:** probes on old and new binaries, clippy, fmt, filtered `tests/compiler`, `--known`, pre-push, expectations.
   - Wasted: one clippy/test run I killed after changing the source again; a unit-test filter `view_changes::` that matched 0 tests; a `view_change` filter that matched none; expectations run once with nothing staged (skipped) and then twice in a row.
   - My `pkill -f` pattern could have hit another agent's test run; the process list just before showed none.
4. **One change:** in `builder.md`'s probe-matrix rule, add: "for a fix that accepts more programs, also change the source afterwards while the result is still used". That would have shown the NK2305 before the first build.
5. **What the issue lacked:**
   - `broke I7`: no cause, and it wasn't marked as unknown. The same defect was in every place ADR-387 D1 names, not only `comptime`.
   - `rules-gap`: it did not name the deciding ADR (ADR-387 D1); I did not re-check `docs/issues.md` for a rule on this.
   - `knowledge: Core | A program under tests/compiler/tests/known/ is refused with NK1148 by nikaia check, so copy it elsewhere to probe it.`
6. **Traps:**
   - Fact: Core | `git diff --cached --name-only` folds a moved test into its new name, so add the deleted `tests/known/` paths to the report's `Files:` yourself.
   - Fact: Core | `nikaia test --known` moves a passing known defect but leaves its `// Known defect` first line, which you rewrite by hand.
   - Fact: lowering | A fact the views pass needs goes through `VcAsk`, `check_walked.nika`, `emit_contracts.nika`, `ledger_columns.nika`, `check/host.rs` and `view_changes.rs`.
7. **Same work area:**
   - Fact: Views and copies | `a_view_copied_out` (`check_expect.nika`) decides ADR-387 D1 copies, `emit_expr.nika` writes the `*`, and `copied_apart` tells `view_changes.nika` which copies hold no view (21e17623, 2026-12-24).
   - Fact: Views and copies | Still refused with NK1103 at 21e17623 (2026-12-24): `match`, `if`, `??` and `catch` whose arms are views of a type that copies.
