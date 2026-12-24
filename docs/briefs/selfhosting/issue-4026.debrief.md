1. **What cost the most:** bootstrapping the checker fix. The binary I first built from the new code lowered `for (a, b, c) in xs.iter().take(25)` wrongly, which forced a temporary `.clone()` form. My first, broader fix then added `*` to `zip`/`enumerate` parts and broke 6 lowered files with E0614. I had to restore them from HEAD and run about 3 extra build rounds, one of which re-proved std for over 10 minutes.
2. **What I looked up that the brief could have given:**
   - `lowered.rs`'s digest forces one commit across all lowered files, so "one commit per item" isn't possible.
   - Cache keys include `compiler_identity`.
   - Ledger cache entries live in `~/.cache/nikaia/lower-std/<key>/lowered.rs`.
   - Nikaia idioms: lambdas are `fn(a) {}`, `throws` is reserved, use `Instant.since`, and a map value is changed through `let mut c = m[k] ?? return`.
3. **Checks:** the `std` test, both new test programs, `tests/compiler` filters (lent, tuple, for_, walk), `sysroot::` unit tests, clippy, fmt, pre-push, the fixpoint, an md5 comparison of ledger entries, and salted `NIKAIA_LOWER_TIMES` runs. Wasted: the second salted run, which only printed "unchanged", and the pre-push for the split commit, which the digest made impossible.
4. **One change:** builder.md should say that a checker or emitter fix changes every lowered file. Probe it on the whole std (`lower-std` with the new binary, then `git status lowered/`) before building on it, and keep the old form of your own new code until the fix is in the binary.
5. **What the issue lacked:**
   - `wrong I5`: the oracle "a warm cache from before the change lowers nothing again" can't hold, since every key includes the compiler's identity. A byte comparison of an entry written before and after the change, plus a salted rerun, is what can be checked.
   - `rules-gap`: the issue asked for one commit per item; the lowered digest forbids that.
   - `knowledge: Lowering | lower-std's ledger cache entries are files whose first line is trusted/untrusted, in ~/.cache/nikaia/lower-std/<key>/lowered.rs`.
6. Traps for the next builder:
   - Fact: Core | A commit with any `lowered/*.rs` must include `lowered.rs` (LOWERED_DIGEST), so changes that share lowered output go in one commit.
   - Fact: Lowering | A checker fix lowered by the old binary takes effect only after a build; your new code must compile under the old binary's lowering first.
   - Fact: Lowering | `for (a, b) in xs.iter()` lent-part rules differ for `zip`/`enumerate`/`copied()` (emitter already copies) vs plain destructuring (`parts_of_a_lent_item`).
7. Facts for the work area:
   - Fact: CI and caches | `NIKAIA_LOWER_CACHE_SALT=x NIKAIA_LOWER_TIMES=1 target/fast/nikaia lower-std` forces a full lowering with phase lines; the ledger phase of the largest package took 112-117 s (2026-12-18, run on 5f0dcd13).
   - Fact: CI and caches | The tools package's kept ledger entry is 4779 B, md5 19cc5b044040, the same from the Rust and Nikaia writers (2026-12-18, 5f0dcd13).
