1. **Cost:** the build cycles took the most time: four `cycle.sh` runs, two of them back to back at the end. One extra run was for the `Shared<..>` spelling, another for undoing `fmt`'s 240-line reshape of `check_core_method.nika`.
2. **Looked up:** every place that reads `empty_lists`, how a walked list's type is written back (`number_lets`), how a `Shared` is spelled (`written_name`), and ADR-285 D43 and ADR-135 D2.
3. **Checks:** `an_empty_list` and `a_map_` tests, fails-before runs, clippy, fmt, `it` `specification::`/`list_literal::`, and pre-push twice.
   - Wasted: the first clippy run, because `head` cut off its verdict, and part of the `specification::` search, because `COMPILES.txt` was already stale.
   - Not repeated: I did not rerun `it` or `--both-settings` on the final build of the second commit.
4. **One change:** `builder.md` should say to run `nikaia fmt` on a scratch copy first and apply only your own hunks. *Core* suggests `git add -p`, but also says it is refused.
5. **Issue lacked:**
   - `broke I7`: the cause was traced only for `Vec()`. `Shared([])`, `Vec(capacity: n)`, tuples and maps in a hull fail the same way and weren't named.
   - `knowledge: Core | The NK1153 marks are set in check_core_stmt_let and reported in check_buildtime.nika; check_function.nika only triggers the report.`
6. **Traps:**
   - `Fact: Tests and the gate | --bless-stderr with a broad --filter creates a .stderr for unrelated tests that had none, so filter on the exact new test name and check git status.`
   - `Fact: Tests and the gate | Judge clippy by its exit code, since cargo's unused-dependency warnings fill a head-limited grep before the verdict.`
   - `Fact: Tests and the gate | A changed specification::what_lowers verdict is checked by lowering that block with $NIKAIA_OLD and the new binary; the same Rust means your change did not cause it.`
7. **Same area next:**
   - `Fact: Empty collections (NK1153) | Marks: flow.empty_lists, empty_maps, empty_hulls and taken_apart, keyed by the let's start byte; check_core_expr_variable clears a mark on any read, and check_core_method_an_empty_map_read names the reads that keep it.`
   - `Fact: Empty collections (NK1153) | HashSet() and BTreeSet() are still unmarked at b0fd3db2 (2026-12-22); marking them as maps would wrongly keep the mark across remove(x).`
