1. **Most cost:** bisecting CBMC's memory blow-up with about ten `cargo kani` runs, each 2–8 minutes, and I went past the 40-turn time box. The first useful cut, `kani::assume(false)` at the terminal test, came late; it should have come first.
2. **Looked up:**
   - ADR-proof-kani-v1, amendments 1 and 7: the unwind bound of 17 and the write model.
   - The kani-crate layout (where `nikaia test --kani` writes the crate, and how it pulls in nikaia-std by path).
   - The cargo kani flags and the 8 GB cap.
   - The brief could have named all of these.
3. **Checks run:**
   - Useful: the reproduction on `develop` (status 139); the variants with the error path or the whole write cut out, which found the causes; the final real `nikaia test --kani`; build, clippy, fmt, pre-push and the `stdout` / `a_closed_reader` filters.
   - Wasted: the runs with `OUT_SIZE` 64 and with the terminal test fixed to false; the decision had already ruled out both as causes.
   - My first report draft also held two timings I had not measured (one for the `OUT_SIZE` 64 run, one for the reproduction on `develop`); I removed them before committing.
4. **One change:** an order with a CBMC verdict as *Done when* should be measured first on the cheapest stub of the primitive, under `ulimit -v`, stopping at the first out-of-memory. The OOM was the deciding fact and could have shown in about 3 turns.
5. **What the issue lacked:**
   - `rules-gap`: amendment 7 was decided without a measured probe of its write model; one run would have shown the out-of-memory.
   - `knowledge: Kani | std::io::Error drop (bitpacked Repr, dyn Error recursion) and IoSlice::advance_slices unwind to the bound, and blow CBMC memory on any harness that writes.`
   - `knowledge: Kani | std::io::stdout() under Kani unwinds Once::call, Mutex::lock_contended and ThreadId::new (68 each), so Rust's stdout handle must stay off the kani path.`
6. Fact: Kani | Cut the path with `kani::assume(false)` at a point first, to locate CBMC's cost before trying model variants.
   Fact: Kani | Run `cargo kani` on a copy of the generated kani-crate under `ulimit -v 6000000`; an OOM run on the shared machine otherwise takes other processes down with it.
7. Fact: Kani | Probe `shown(4)` (println after an assert) via `nikaia test --kani`: `develop` gives CBMC status 139; with the stdout arms of commit 2c69d1df it runs out of memory after 4m20s under the 8 GB cap (2026-12-21).
   Fact: Kani | The same probe cut off at the terminal test verifies in 123 s of verification time, about 2m15 in total (2026-12-21, scratch crate, working tree before 2c69d1df).
   Fact: Kani | Key file `crates/nikaia-std/src/io.rs`: the kani arms `Descriptor`/`KaniOut`, `descriptor_taken` and `stdout_terminal`; the remaining cost is `Fd::write`'s retry loop.
