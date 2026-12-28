1. **Most time:** cold `lower-std` runs. One run was cut off when the session ended. The next two gave different walk counts, because the proofs file's traces changed between runs. I also lost minutes to an earlier `nikaia check` of `bounds_walk.nika` that passed 120 s and that I killed.
2. **Looked up:** how a walk's trace is built (`proofs_trace_of`, a SHA-256 of every kept question key in order, repeats included). I also looked up the `WALK_VERSION` x/y rule and that only the major part enters the walk key (`bounds.rs`), and that `pre-push` requires the raise for any change to `bounds_walk.nika`.
3. **Checks:**
   - Useful: the cycle, the lowered diff, the 188 bounds tests, the failures rerun on `$NIKAIA_OLD`, and `pre-push`.
   - Wasted: the direct `nikaia check` of a compiler file, and one extra cold run to see whether the counts settle (they do not while the proofs file changes).
4. **Change to builder.md:** a counting recipe for walk counts (a temporary `eprintln` guarded by an env var, before and after in the same run) would have saved two cold runs.
5. **What the issue lacked:**
   - `wrong I5`: "the lowered files stay byte for byte the same" is false. The proofs file's whole-file trace hashes repeated questions, so `nikaia.proofs` and `LOWERED_DIGEST` change.
   - `wrong I5`: the 360-walk base depends on whether the proofs file's traces are adopted, so a re-count does not reproduce it.
   - `knowledge: Ledger and bounds proofs | a change to any walk file needs a WALK_VERSION raise, enforced by pre-push's walk-version step`.
6. Facts:
   - `Fact: Core | nikaia check on a crates/nikaia-compiler/src/*.nika file can run past 120 s; use the lower-std cycle's first, old-binary run to see refusals.`
   - `Fact: Ledger and bounds proofs | dropping repeated bounds questions changes the whole-file trace in nikaia.proofs (proofs_trace_of hashes every kept key, repeats included), so the proofs file changes even when what is proved does not.`
7. Facts:
   - `Fact: Ledger and bounds proofs | fields_round body walks are counted with a temporary env-guarded eprintln per bounds_aggressive call in fields_round, on a cold lower-std (fresh NIKAIA_LOWER_CACHE_SALT), counted with grep -c.`
   - `Fact: Ledger and bounds proofs | at 005f255e7 (2026-12-20) a cold lower-std walked 346 fields_round bodies and skipped 206 (552 without the skip), with the proofs file already rewritten; on a freshly changed one it walked 389 and skipped 268.`
   - `Fact: Ledger and bounds proofs | the next hot spot named in #4346 is about 92 walks that find the same result under changed field_bounds; a memo would need to track which field_bounds entries a walk reads (bounds_rules.nika 3666, 3672, 3873).`
