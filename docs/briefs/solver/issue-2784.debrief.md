1. **Most turns.** Learning that item 1 was already built. My probes showed it in about 10 turns, but I only found the commit for #1758, which also named the map-values cause, around turn 40, via `git log -i --grep='map value'`. Reading through `bounds_rules.nika` to judge whether to build D5 for map fields also cost turns.
2. **Looked up.** ADR-prover-found-facts-v1 D2/D3/D5, the decisions about map values. Where rule candidates are admitted (`rules_candidates` in `bounds_rules.nika`). That `check --asserts` lists each rule as found or not found, with the method that breaks it. That a single-file probe needs `use std::collections`, not `use collections`.
3. **Checks.**
   - Useful: `check --bounds` on the probes and on the package (30 s), `--bounds-trace 866`, `check --asserts` on the package, the test with `--bless` and then `--both-settings`, pre-push.
   - Wasted: the first two map probes (wrong `use` form), and reading the `fields`/`built` code of `bounds_rules.nika` only to decide against building.
4. **One change.** The driver could add a "Prior commits" block to the brief: the output of `git log -400 --grep` on the issue's key function names (here `form_var`), not just the issue number. That would have shown the #1758 commit and its stated cause at once.
5. **What the issue lacked.**
   - `wrong I7`: it treats the nullable result as the cause, but the fix for #1758 had already built that, and the same commit message named the real cause (map values).
   - `broke I5`: no probe of the real sv_simplex shape, a value read out of a map field.
   - `knowledge: Ledger and bounds proofs | check --asserts on a package prints, for each candidate rule of a type, "found" or "not found" with the method that loses it; this is where to start when a field-length proof is missing.`
6. **Facts (traps).**
   - Fact: Ledger and bounds proofs | Type rules (`rules_candidates`) admit only `Vec`/`List` fields, so nothing bounds a map field's values by another field's length (D5 with D3's end is not built); an index read through a map value stays checked.
   - Fact: Probes | A single-file probe uses a map as `use std::collections` plus `collections::BTreeMap()`; a bare `use collections` is NK1339 and `HashMap()` alone is NK1135/NK1117.
7. **For the next builder here (Ledger and bounds proofs).**
   - Fact: Ledger and bounds proofs | `target/fast/nikaia check --bounds packages/logic/src/main.nika` takes 30 s of wall time and covers the whole package. sv_simplex: 417 indexes, 150 proved; 143 operations, 67 proved (2026-12-05, HEAD 15d7f8848).
   - Fact: Ledger and bounds proofs | SvSimplex's length rules such as `bound_at.len() == upper.len()` are not found (the "breaker" is `check`; for `var_col` it is `feasible`), although only `new_var` pushes those lists. That keeps `tighten` lines 866-899 checked (2026-12-05, 15d7f8848).
