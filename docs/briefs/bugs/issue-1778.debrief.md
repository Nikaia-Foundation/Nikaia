1. **Most cost:** follow-on effects of seeding the taint. Ten std sites were newly refused, the lowered Rust hit a borrow error, an inner call was refused twice, an operation was recorded twice, and NK1308 started firing inside callees. That last one broke `scripts/pre-push.nika` at run time, and I only found it when pre-push ran at the end. Each of these cost a full `lower-std` and build cycle.
2. **Looked up:** where taint is seeded and read (`prover_function`, `outside_source`, `an_unwritten_check`). Also how a callee's bound is carried to the caller (`precondition_at`, `claim_at_entry`, `unwritten_call`), and that raw sinks have their own carry, `raw_sink_carried_param`. The brief could have named these entry points.
3. **Checks:**
   - Useful: the probe matrix p1–p8, the `outside`/`an_index` test filters with `--both-settings`, the old-binary runs, pre-push with `expectations`, and clippy.
   - Wasted: the first clippy and expectations run happened before the NK1308 rework, and pre-push failing there told me nothing about the expectations. One cycle was lost to a `ref walk` that had to be `mut` (NK1138), which reading the callee's signature would have caught.
4. **Biggest saving:** for prover or taint changes, builder.md should require `nikaia check scripts/*.nika` (or at least pre-push) with the new binary in the first probe round. Scripts are the largest consumer of outside data, and they show sink and run-time effects early.
5. **What the issue lacked:**
   - `rules-gap`: the issue did not say whether "taint the parameter" covers only NK1302 or every outside-data check (NK1308 sinks, NK1303 operation records). The decision covered only NK1302, but the mechanism reaches all of them.
   - `knowledge: Ledger and bounds proofs | taint in scope.tainted is read by the bounds, the operation records and the raw sinks alike, so seeding a name affects all three unless the source is marked.`
6. Fact lines:
   - `Fact: Ledger and bounds proofs | Under raw-sinks = "warn", NK1308 on a list puts a run-time check on every element, which refuses even the program's own literal "--"; a change that widens NK1308 can break scripts at run time.`
   - `Fact: Core | A prover change can refuse latent std sites; run the first lower-std with $NIKAIA_OLD, so the refusals are listed before the new binary blocks the build.`
7. Fact lines:
   - `Fact: Ledger and bounds proofs | Outside-data seeding for private callees: ProverOutside.entered (prover_calls.nika) and the marked sources (outside_entered_mark); prover_goal_carried and carried_to_caller keep bounds statable over the params at the call (commit 4e27360dc, 2026-12-12).`
   - `Fact: Ledger and bounds proofs | The lower-std fixpoint held after two rounds (lowered md5 71e4a5ae…), and pre-push expectations were green (792 tests) at 4e27360dc, 2026-12-12.`
