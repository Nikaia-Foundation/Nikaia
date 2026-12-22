1. **Time:** The unproved check on `assets.nika` takes over 2 minutes, which is past the tool timeout. I ran it three times, once with its output cut by `head -400`. The `lower-std` plus build cycle took about 20 minutes, and I mostly waited on it.
2. **Lookups:**
   - Which counts the ratchet compares: per file, or the total.
   - That `nikaia.unproved` may only fall.
   - How `check_scope.nika` writes loops the prover accepts.
   - Where the per-site errors come from (`check --unproved-checks=error`).
   - That `scripts/unproved.nika --refresh` exists.
3. **Checks:**
   - Run: the unproved check three times, `lower-std` plus build, the `simd_lookup` and `short_copy` tests, `commit.nika`.
   - Wasted: the first two full-output runs, one cut by `head` and one killed by the timeout.
   - Not run: `pre-push.nika`, clippy (no Rust changed), the `expectations` step.
4. **Brief change:** Say where the red step comes from: `unproved.nika --check`, the "guarded where the value arrives" rule, and the fact that the per-site list needs a single background run written to a file. The brief should also say that a ledger counts per file, so I can't tell which site is "the new one".
5. **Issue gaps:** `complete`. A QA brief doesn't carry an issue.
6. **Traps:**
   - Fact: Ledger and bounds proofs | The prover does not follow `self.scope[f][slot]` after a call on `self` or through `ref mut self`. Use a small helper whose own `while at > 0 { at = at - 1; self.x[at] }` loop does the indexing, and read the rest via `binding()`.
   - Fact: Ledger and bounds proofs | A value from a call (a count, a map `get`) needs a guard like `x > 4096 || x < 0` before `x - 1` or `2 * x`. A `length <= N` bound alone leaves the lower side unproved.
   - Fact: Core | A `python` replace chain on a `.nika` file can delete a line you just inserted if a later `replace` matches it; re-read the result before running.
7. **Next builder:**
   - Fact: Ledger and bounds proofs | Files are `scripts/unproved.nika` (`--check`, `--refresh`) and `crates/nikaia-compiler/src/nikaia.unproved`. `nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error` lists every site and takes more than 120 s, so run it in the background to a file.
   - Fact: Ledger and bounds proofs | On 2026-12-21, at the commit after 4a9efdb2, `unproved.nika --check` showed `crates/nikaia-compiler/src: index 1006, overflow 1004, division 3`. A cold `lower-std` plus build plus `lower-std` took about 20 minutes.
