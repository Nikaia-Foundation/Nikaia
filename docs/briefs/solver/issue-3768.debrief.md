1. **Most time:** the three build cycles took about 17 minutes each. `lower-std` re-proved std after the `bounds_walk.nika` change (7m42s). Then two `ledgers.nika` runs took about 5 minutes each. The biggest surprise was that after the issue's fix, four other parts were still quadratic, and I needed several callgrind rounds to find them.
2. **Looked up:** that `m.get(k) ?? return` gives a mutable view of a map entry (#952). That Nikaia's `contains` lowers to Rust's `str::contains`. That `TermArena.mentions` walks the whole term while `mentions_numbered` uses each node's index of the names it reads. How to add a perf row without recording it (`0 2 -`).
3. **Checks:** callgrind at N=64/128/256 after each commit; `check --bounds` on drive and gate compared with HEAD's output; 333, then 613, filtered tests; ledgers check and refresh; pre-push. Wasted: one `ledgers --check` run, since I refreshed right after anyway, and a first `fmt` run that rewrote 535 lines I then had to undo.
4. **One change:** builder.md should say that a cost bound like "≤1.5 M per added line" needs a whole-profile diff between two sizes first (`callgrind_annotate --inclusive` at N and 2N, ranked by B−2A). That finds every quadratic part before the first edit, instead of one per build cycle.
5. **What the issue lacked:**
   - `broke I7`: the issue named only the bounds walk's growing term (the trace confirmed it). It missed the checker's open-number copies, the prover's `renamed`/`rebind`, the report's `binding_reason`, and the `bp_pre_walks` callback.
   - `broke I11`: Files and limits left out `check_numbers4.nika`, `prover_scope.nika`, `prove_terms.nika` and `bounds_reasons.nika`, yet Done-when needs them.
   - `knowledge: Core | `nikaia fmt` at bc8924b97 re-indents multi-line `if` bodies in files the facts call already formatted.`
6. Fact: Core | `nikaia fmt` (bc8924b97) rewrites continuation-`if` bodies across `bounds_walk.nika`, `check_numbers4.nika` and `prover_scope.nika`; format a scratch copy, and keep your own lines in the committed layout.
   Fact: Ledger and bounds proofs | A change to the bounds walk's fact shapes rewrites `nikaia.proofs` in nine projects; run `scripts/ledgers.nika -- --refresh` and commit them with the change.
   Fact: Prover | `TermArena.mentions` walks the whole term; in loops over a growing history, use `variable_id` once and then `mentions_numbered`.
7. Fact: Ledger and bounds proofs | Measure: `valgrind --tool=callgrind target/fast/nikaia check --bounds rN.nika` (N lines of `s = s + k`): 185.9/274.9/529.3 M at N=64/128/256 at ba96ae921 (2026-12-15), against 227.3/441.1 M at N=64/128 at bc8924b97.
   Fact: Ledger and bounds proofs | What remains at ba96ae921: `bounds_reasons.nika` `binding_reason`→`scope_of`/`holds_site`, 134.6 M at N=256 against 34.7 M at N=128 (2026-12-15).

Note: `tests/compiler/tests/bounds_sum_chain.nika` was changed on disk after my commit fcc47a1bb. That change is not mine, and I left it alone.
