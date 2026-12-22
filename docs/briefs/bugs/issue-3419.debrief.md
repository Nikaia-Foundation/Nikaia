1. **Most cost:** rebuilding the issue's probe by hand. The Found gave only the consumer's snippet, with no library package, manifest or command. On top of that, my first probe added a `moved(p)` call that hands `p` on, which rightly drops `p.end`. That gave a false NK1300 and cost a round. Tracing where `prover_parameter_fields` and `prover_literal_fields` are called in `prover_walk.nika` (a 400 KB file) came second.
2. **Looked up:** ADR-prover-walk-v1 D3 (a `let mut` binding and a `mut` parameter are in scope for a field-path name). Also ADR-369 D2 (the consumer keeps a dependency type's rule at each write, through `prover_field_write` and `prover_rule_kept`). And the ledger shape: `own.types` / `library.types` mapping to a TypeContract with fields and rules. Plus `elements_change` / `elements_stay` in `bounds_basic.nika`. The brief could have named all four.
3. **Checks run:**
   - one cycle: lower-std, build, lower-std, fixpoint stable
   - the new test with `--both-settings`, which passes, and on the unfixed binary, where it fails
   - four `--filter` groups: dependency_type, rule, mut_parameter, literal, all green
   - `pre-push` including expectations, green
   - the commit dry run

   None was wasted. The filter runs overlapped, but they were cheap.
4. **Change that would save the most:** the brief should give a dependency-rule Found's whole two-package probe (lib manifest, `lib.nika`, app manifest, `main.nika`, and the `nikaia check` command), or point to an existing test that writes both packages in `fs::scratch` to copy from.
5. **What the issue lacked:**
   - `broke I5`: the Found's probe was not copied whole; the library file, manifest and command were missing.
   - `knowledge: Lowering | lower-std after a prover_walk change also rewrites crates/nikaia-std/src/compiler/nikaia.proofs, which the cycle's git-status line does not show but the commit must include.`
   - `knowledge: Core | a field write to a type of the own package is not checked against its rule, so only a dependency type reproduces this class of prover bug.`
6. Fact: Core | The cycle's `git status` line watches only `lowered/`; also check `nikaia.proofs` (compiler and tests/compiler), which lower-std and test runs rewrite and which belong in the commit.
   Fact: Ledger and bounds proofs | A probe of a dependency rule must not hand the value to a call after the write: the call ends the field's name and gives a false NK1300.
7. Fact: Ledger and bounds proofs | Field names of a mutable value are made in `prover_walk.nika`: `prover_parameter_fields` / `prover_parameter_path`, `prover_dependency_fields` (fields read from the ledger) and `prover_mutable_literal`, which uses `elements_change` / `elements_stay` from `bounds_basic.nika` (272cd869, 2026-12-12).
   Fact: Ledger and bounds proofs | To reproduce a dependency-rule bug, copy the two-package test `tests/compiler/tests/a_dependency_types_field_kept_by_a_let_mut_or_a_mut_parameter_is_a_prover_name.nika` (272cd869, 2026-12-12).
