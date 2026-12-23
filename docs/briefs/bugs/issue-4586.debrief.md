1. **Cost:** two `lower-std` + build cycles, 20 min and 7 min 42 s (the second includes a few filtered tests). The second was needed only because `nikaia fmt` mixed old-style hunks (#4100) into `check_core_ops.nika` and `check_core_places.nika`. Next was asking why the copied-out defect already passed: I wrote #4539 into the report from ancestry alone, and an older binary disproved it just before the commit.
2. **Looked up:** the callers of `a_map_read_kept`, that struct literals and `with` have separate field functions, and that `index::OrMaybe` copies an `Option<&T>` itself.
3. **Checks:** probe matrix on old and new binary, `--known`, two new tests (they fail on the old binary), 491 touched tests, clippy, pre-push with 1007 expectations, `lower-std` fixpoint. Wasted: the first full cycle, one probe round lost to my syntax slips (`mut` without `let`, a missing `use`), and a pointless `sed -i` on `/dev/null`, which sed refused.
4. **One change:** in `builder.md`'s cycle, say to take fmt's unrelated hunks out before the first `lower-std`, ideally with a script that keeps only non-whitespace changes.
5. **Issue lacked:**
   - `wrong I5`: the copied-out defect was listed as broken but already passed on `develop`.
   - `wrong I7`: the cause is not list-only; map reads in a field and the left of `?? b` failed the same way.
   - `rules-gap`: a pinned known defect does not name the binary or commit it was seen failing on, so "name the commit that fixed it" could not be answered.
6. **Traps:**
   - `Fact: Core | Take the whitespace-only hunks of nikaia fmt out of a compiler .nika before the first lower-std, or the clean-up costs a second cycle.`
   - `Fact: Tests and the gate | Before naming the commit that fixed a known defect, run the probe on a target/bins binary that lacks it; ancestry alone named the wrong one in #4586, and old binaries still build against today's std.`
   - `Fact: Core | After the test and pre-push run of #4586, packages/logic/nikaia.lock and nikaia.proofs were modified without being edited (writer not traced), so check git status before the commit.`
7. **Same area** (reads kept as a `T?`):
   - `Fact: Reads kept as T? | The rule is a_map_read_kept in check_reads.nika; its callers are in check_core_stmt, check_arguments, check_core_call_on, check_core_leaves, check_core_places (literal and with) and check_core_ops (??).`
   - `Fact: Reads kept as T? | At 0b120e96 (2026-12-22) a name bound to first()/last() and then kept, ys.first() ?? o ?? "-", and a ref String? let over get ?? null are still NK1343; the probes are in the Found lines of issue-4586.`
