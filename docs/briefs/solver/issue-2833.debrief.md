1. **Most time:** waiting. The bounds change re-proved std: a `lower-std`, build, `lower-std` cycle, then a fixpoint build and a third `lower-std`. On top of that, the logic package `--bounds` diff and two `ledgers.nika` runs (`--check`, then `--refresh`) took about 5–7 minutes each. The reasoning itself took few turns.
2. **Looked up:** D5 in ADR-prover-found-facts-v1; the commit that built the D5 map rule ("a map field of whole numbers gets an index rule", Part of #3269); how nullable results flow (#1758, `bounding_found_whole`); and whether `TermArena` hash-conses its terms (it does not). The brief could have named the D5 map-rule commit and `rules_element_facts`/`rules_read_base`.
3. **Checks run:**
   - The probe matrix on HEAD's binary (6 shapes): it split the issue into two gaps before any build, so it was very useful.
   - Negative soundness probes, the neighbouring `.bounds` tests, clippy, pre-push, and `ledgers --check`/`--refresh`.
   - Wasted: the first `ledgers --check` piped to `tail`, which showed only warnings, so I ran it again with a grep. Also `nikaia fmt` on the two compiler files, which rewrote about 650 HEAD lines that I had to back out.
4. **One change:** builder.md should say "after a `bounds_*.nika` change, run `ledgers.nika -- --check 2>&1 | grep -E 'stale|searched'`, and refresh only if something is stale". It should also warn that `fmt` may not be clean on HEAD.
5. **Issue:**
   - `wrong I7`: "bounds_walk knows no fact of a map element" was out of date. The D5 map rule already proved `m.get(k) ?? return`; the real gaps were the bare nullable `get` and the missing null state of `x ?? d`.
   - `knowledge: Prover | the walk had no null state before #2833; a nullable name's facts hold "where present", as with #1758's found results.`
6. Facts:
   - `Fact: Core | bounds_rules.nika and bounds_walk.nika were not fmt-clean on HEAD ba0b80df7 (2026-12-14): fmt rewrote about 650 lines; keep only your own hunks by diffing fmt(HEAD) against your file.`
   - `Fact: Prover | `x != null` is the fact `x.null# <= 0` (bounding_nullness), and `bounding_lin` reads `x ?? d` as `x` only where `bounding_present` finds that fact; a change of `x` forgets it as a path within `x`.`
7. Facts:
   - `Fact: Ledger and bounds proofs | measure a package with `check --bounds packages/logic/src/main.nika` on $NIKAIA_OLD and the new binary in parallel and diff the two (about 5 min, 2026-12-14, 4f479b77d); #2833 moved one site, prover_arena.nika:143.`
   - `Fact: Ledger and bounds proofs | sv_simplex's `tighten` indexes (`self.upper[v]`, `self.values[v]`) stay checked as D11 parameters whose callers prove no bound, even with form_var's map reads bounded (2026-12-14, 4f479b77d).`
