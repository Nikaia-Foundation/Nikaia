1. **Most cost:** the emitter defect. `occ[form[at]].push` failed with NK1343 inside the rod build, and chasing it to the place flow in `emit_core_index_expr` took time. After that came the compiler cycle and the commit order: the lowered digest forced the solver commit first and the compiler commit after it. Earlier turns went to seeing no trace because `solver.nika run` captures stderr.
2. **Looked up:**
   - `with` is a reserved word.
   - `sort_by` and `HashMap` signatures in `std.contracts`.
   - The `LgLin` sign convention (sum + constant ≤ 0).
   - Where the five-slowest baseline lives (the issue-4285 report).
   - That `lowered/logic` is a lagging copy of `packages/logic`.
3. **Checks:**
   - Useful: trace counts, callgrind on the five files, QF_LIA old vs new, package test, compiler test, clippy.
   - Wasted: none, really. The QF_LIA run at the default case budget leaves the big SMPT files unknown in both rods, so it only checks the small files.
4. **One change:** the brief should say that a compiler fix in this lane regenerates `lowered/logic` and needs `lowered.rs`, so the `packages/logic` commit goes first.
5. **What the issue lacked:**
   - wrong I7: the issue suspected rescans; the insertion sort in `lg_sorted_places` (589 M moves) was the larger cost.
   - rules-gap: no paths for the baseline figures; they sit in the issue-4285 report.
   - knowledge: Solver | Run the rod directly (`$R new:cases=1099511627776 FILE`) to see stderr traces; `solver.nika run` swallows them.
6. **Traps for the next builder:**
   - Fact: Solver | `crates/nikaia-compiler/src/lowered/logic/` lags `packages/logic` under the pin, so any `lower-std` rewrites it, and `commit.nika` then requires `lowered.rs`; commit the package change before the compiler change.
   - Fact: Solver | `scripts/solver.nika run` uses a default case budget of 1024, so the slow SMPT files answer `unknown (cases)` there; to measure them, pass `new:cases=1099511627776` to the rod.
   - Fact: Core | `nikaia fmt` re-indents a space-indented `.nika` file with tabs, so the diff of a small change covers the whole file; check `git diff -w`.
7. **For the next builder in this area:**
   - Fact: Solver | 2026-12-20 ed6eeac17: five slowest SMPT files 64.1 G total (SharedMemory-000050-RF 8.41, RwMutex-r0010w0500-RF 24.33, Referendum-1000-RC 18.71, RwMutex-r0010w1000-RF 8.35, RwMutex-r0010w0500-RC 4.27).
   - Fact: Solver | 2026-12-20 ed6eeac17: `lg_contradictory_in` costs 0.29 G self on SharedMemory; the top costs now are `SvSimplex` pivot/check_node/feasible and `sv_eliminate`.
   - Fact: Solver | Measure with `valgrind --tool=callgrind $(nikaia run scripts/solver.nika -- build) new:cases=1099511627776 FILE`.
   - Fact: Solver | 2026-12-20 ed6eeac17: QF_LIA with `--timeout 10` solves 507/581 with 0 wrong.
