1. **What cost the most:** caches made results look unchanged when they had changed. `check --bounds` on `packages/logic` gave an old answer twice: once from a cache keyed on file content (the instrumented binary printed nothing), and once from walks kept across the `y` walk-version raise plus the committed `nikaia.proofs`. The scratch reductions (c to k.nika) also cost about 10 turns before the real cause, a test-block literal, showed up.
2. **What I looked up:** ADR-prover-loops-v1 D18 and D19, where the candidates are dropped (`rules_candidates` `lost`, `bounds_tests_changed`), and `NIKAIA_NO_CACHE`. That last one doesn't cover the package check.
3. **Checks run and wasted:**
   - Useful: the instrumented builds (2), the cycle plus its fixpoint, the touched tests, the fails-before run on the old binary, pre-push, and the from-scratch rebuild of logic's ledger.
   - Wasted: the first 10-minute trace on the real file, which was cached and showed little; the single-file reductions without test blocks; a plain `nikaia build` of the logic copy, which kept the old walks; and an uncached run that was in fact cached.
4. **One change that would save the most:** in the brief or builder.md, say: "A `check --bounds` of a package reuses kept walks and its `nikaia.proofs`. Measure a walk change on a copy with no `target/` and no `nikaia.proofs`, and append a byte to the file each time."
5. **What the issue lacked:**
   - `wrong I7`: the issue said the cause was unknown, and the last run suspected the rule round on `sv_big_reduced`. In fact a `test` block's struct literal dropped the candidates under D18.
   - `knowledge: Prover | after a walk change, run --bounds-trace on the real package first, because "rules: none" with no "lost rule" row means the rule was never a candidate (lost/dropped in rules_candidates), not a failed rule check.`
6. **Traps the next builder will meet:**
   - Fact: Prover | `bounds_tests_changed` (D18) used to treat every literal in a file's own `test` block as a write of its fields, which dropped every found rule over them; since 8f75065ad a test literal is checked by what it builds each field as, like the file's other literals.
   - Fact: Core | `nikaia check` keeps results keyed on file content, so after rebuilding the compiler, append a byte to the probe file or an unchanged result may be stale.
   - Fact: Prover | a `y` raise of WALK_VERSION does not walk kept results again, so a plain `nikaia build` writes no new `nikaia.proofs`; delete `target/` and `nikaia.proofs` in a copy, build, and copy the ledgers back.
7. **For the next builder in this area (Ledger and bounds proofs):**
   - Fact: Ledger and bounds proofs | Measure a fresh walk with `cp -r packages/logic/{src,nikaia.toml,nikaia.lock,nikaia.contracts,nikaia.derived} COPY; cd COPY; nikaia check --bounds src/sv_simplex.nika` (about 3 min uncached).
   - Fact: Ledger and bounds proofs | 2026-12-16, 8f75065ad: `sv_simplex.nika` proves 211 of 448 indexes (208 at f222d715c), and `sv_big_coef` no longer panics.
   - Fact: Ledger and bounds proofs | `self.big_rows[r].ks[at]` (`sv_simplex.nika:1904`) is still checked under #384 (a field of a non-name value).
