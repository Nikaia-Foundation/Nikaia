1. **Most turns:** chasing two proofs the change lost (`maps.nika:347 self.parent[up]` and `sv_simplex.nika:2834 self.row_at[r]`), about 25 turns. The verdict changes with `--bounds-trace`, so the trace could not show the failing run. I committed with both losses as `Found:` lines, with no small probe and the cause unknown. Each whole-compiler `check --bounds` costs 8.5 min and each `lower-std --bounds` about 5 min.
2. **Looked up:** how `lower-std --bounds-trace FILE:LINE` matches files; how `ledgers.nika --check/--refresh` works; that `hand_over`/`add_taken` replace rather than merge; where the waves loop lives (`panics.rs` `infer`). The brief could have named `panics.rs:infer` as the place where the waves are driven.
3. **Checks run:** the new test (blessed; it failed on the old binary), 12 multi-file bounds programs, `ledgers --check`, clippy, pre-push, and logic and `lower-std --bounds` before and after. **Wasted:** the first `check --bounds` of the compiler (piped through grep without file context, killed); the trace of `maps` through `check` (it said "no goal" at most files); `nikaia fmt` on scratch copies, which mangles braces even on HEAD's file.
4. **One change:** builder.md should say "a re-proved unit must be checked against a single-pass run: diff the per-site verdicts of `lower-std --bounds` before and after, with a sites script". I wrote that script late; with it ready, both losses would have shown at the first measurement.
5. **What the issue lacked:**
   - `broke I7`: the issue does not mark whether the within-file rounds can follow D3's narrowing from above; for loop-carried locals they cannot, as far as I could judge.
   - `rules-gap`: no rule makes an issue that orders "measure before and after" name the per-site diff command.
   - `knowledge: Ledger and bounds proofs | a WALK_VERSION raise makes packages/logic/nikaia.proofs stale; refresh it with ledgers.nika -- --refresh in the same commit.`
6. Facts:
   - `Fact: Ledger and bounds proofs | --bounds-trace can change a site's verdict (logic sv_simplex.nika:2834: checked without it, proved with it, 2026-12-20, d63e6bd9), so confirm a lost proof without the trace first.`
   - `Fact: Core | pre-push "expectations" is red on HEAD bccc04a3 for let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it; that is not your change.`
7. Figures and files:
   - `Fact: Ledger and bounds proofs | derived claims across files now settle in package_plan.nika bounds_package_settle, driven by the loop in panics.rs infer; on logic it converges in 3 passes, never reaching BOUNDS_NARROWINGS=4 (2026-12-20, d63e6bd9).`
   - `Fact: Ledger and bounds proofs | lower-std --bounds 2026-12-20: bccc04a3 4774/5681 indexes, 2194/3162 operations proved; d63e6bd9 4778/5679, 2194/3162.`
   - `Fact: Ledger and bounds proofs | packages/logic check --bounds 2026-12-20: bccc04a3 1258/2572 indexes, 782/1429 operations, real 1m42s; d63e6bd9 1259/2572, 786/1429, 1m22s (wall time under load).`

Report gaps:
- **Line limit:** the report runs well past 15 lines.
- **`Gate: green` under a red check:** pre-push's expectations check was red when I wrote `Gate: green`. The two red tests also fail on HEAD's own binary.
