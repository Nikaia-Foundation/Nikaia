1. **Most cost:** making a fn that builds `Shared(...)` stay sync. `callee_named` takes a hull call for an opaque pausing call (NK2202), so rustc failed with E0308 on the first build. To get a first build I hand-edited the generated `lowered/proofs_answers.rs`. A later `lower-std` rewrote it, and the fixpoint held. Seven cold `lower-std` runs (~20 min) followed, because wall-clock `panics` swung 36–42.6 s for the same binary.
2. **Looked up:** the `-> ref T? from x` result syntax; that `Shared[T]?` fields and map-read view results don't compile (two dead-end probe rounds); that `commit.nika` needs `lowered.rs` with any `lowered/` change; that `probe.nika --file` needs a path inside the repo.
3. **Checks run:** old/new `lower-std` with fixpoint, two builds, the proofs tests `--both-settings` on both binaries, clippy, `--lib proofs::`, pre-push, the new hull test on both binaries, 7 timing runs. **Wasted:** one timing run that overlapped pre-push, an early polling waiter (a `sleep` loop I should not have started), and re-probing the Found shapes after p7 first used String (NK1261 noise).
4. **One change:** builder.md should say a `panics`/ledger wall-clock figure needs ≥3 alternating cold runs per binary, nothing else running, mean reported. Or better, give issues a count-based cost measure.
5. **What the issue lacked:**
   - `rules-gap`: its Done-when rests on one wall-clock figure (40.257 s), but single runs here spread ±3 s, about the whole drop. No rule asks for a noise band on time figures.
   - `knowledge: Lowering | a sync fn that builds Shared/SharedMut/Locked drew NK2202 until calls.nika callee_named returned null for hulls (fixed in 95ca221d)`.
   - `knowledge: Core | commit.nika refuses a lowered/ change without lowered.rs, so a defect fix in a .nika can't be its own commit when lowered.rs also carries another change`.
6. **Traps for the next builder:**
   - `Fact: Lowering | reading an optional Shared[T]? field of a lent struct (?? / match / if != null) fails in rustc as NK1343, so hold a non-optional Shared (empty shelf) instead.`
   - `Fact: Lowering | returning map.get(k) as `-> ref T? from x` draws NK1104 today, so return a bool or a clone.`
   - `Fact: Core | scripts/probe.nika --file refuses a path outside the working directory, so copy the probe under target/.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | measure: NIKAIA_LOWER_TIMES=1 NIKAIA_LOWER_CACHE_SALT=<fresh> nikaia lower-std --sysroot <git archive copy>/crates; the compiler package is the third "ledger panics" line.`
   - `Fact: Ledger and bounds proofs | 2026-12-19, 4 cores: compiler-package panics was 39.4 s mean of 4 at 3af0de99 and 36.8 s mean of 3 at 95ca221d; whole-run user time went from 8m00s to 7m07s.`
   - `Fact: Ledger and bounds proofs | the proofs book lives in proofs_answers.nika (ProofsBook, ProofsShelf, proofs_book_for_worker/found/merge), and in_parallel is in crates/nikaia/src/proofs.rs.`
