1. **Most cost:** working out why the issue's program fails. I ran about ten probe shapes (p, v0–v6, b, c, c2, c3, e, f, k) before I saw that `Keep::put` takes only `'static`/`Viewed` values. That limit is in crates/unsafe/tether/src/lib.rs, not in any `.nika` file. The kept-`String?` fix then took two build cycles, because the `.as_deref()` was emitted at the call site and not at the `let`.
2. **Looked up:**
   - ADR-tether-v1 D9, D23 and D24, and the NK2304 row in 30-nikaia-tooling.md.
   - The `Keep::put`/`put_viewed` bounds.
   - buffers.nika `struct_made_by` and `a_struct_of_views`.
   - emit_stmt.nika `emit_stmt_kept` and `emit_stmt_a_kept_name`.
   - Where emit_core_args.nika chooses `.as_deref()`.
3. **Checks run:**
   - The build cycle three times, plus the fixpoint md5.
   - The new test with `--both-settings`, plus the `kept` (132) and `nullable` (32) test filters.
   - The probes, and pre-push including expectations.
   - Wasted: the first build cycle, which fixed only the `let` side. A grep for `.as_deref()` first would have shown the call-site emission and saved it.
4. **Change that would save the most:** builder-facts should say that a value moves into a keep only if it is `'static` or `Viewed`. A builder would then sort a struct or text carrying a lifetime as a gap needing a decision in the first turns, not after ten probes.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause (tether.nika `is_a_buffer` not seeing the read) is false. `check --tethers` sees the read; the keep cannot hold a value with a lifetime.
   - `broke I6`: the issue did not say a decision was open between ADR-tether-v1 D23 (move into the keep) and NK2304 (refuse). So it was filed `ready`, not `decision`.
   - `knowledge: Lowering | tether::Keep::put needs B: Any+Send+Sync and put_viewed needs B: Viewed, so a struct or EitherText with a lifetime cannot be kept.`
6. Fact: Lowering | A kept local is checked with `emit_stmt_a_kept_name`; each emit site that opens or lends a name (`.as_deref()`, `&`) must skip a kept name, or rustc refuses the borrow of the local.
   Fact: Lowering | A nullable `let` put in the caller's keep is bound as `Some(&**t)`, so it is already an `Option<&str>` and is not opened again.
7. Fact: none (no topic section named; the bug was in emitting tether keeps).
