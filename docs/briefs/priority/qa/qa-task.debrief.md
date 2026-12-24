1. **Cost:** establishing where the `fannkuch-redux-v3` instructions go (rebuilding with symbols, reading the loop's disassembly). It did not change the verdict the previous QA run had reached.
2. **Lookups:** the previous QA run's verdict (only its debrief survived, not its report), that perfgate strips the binary (`CARGO_PROFILE_PERF_STRIP=none` restores symbols), and that program builds keep overflow checks on.
3. **Checks:** one callgrind count of the gate's `fannkuch` binary was useful. Wasted: the build against the old `std` (NK1343) and the per-instruction dump. I ran no tests, clippy or pre-push, as nothing changed. I did not recount `check.gate` or the 483b934de4 figure; both are the previous run's.
4. **One change:** the driver should hand a second QA run the first one's report, and not start QA again on rows it already reported as blocked.
5. **Missing from the input:**
   - The previous QA report and its verdict: `rules-gap`.
   - `develop`'s own figure for each red row: `rules-gap`.
   - `knowledge: CI and caches | CI run 51525646664 skipped the x86 "suite / perf" job (previous QA run), so a green develop does not show that the x86 perf rows hold.`
6. Fact: Core | An older `std` (through `NIKAIA_SYSROOT`) may not build with the current compiler (NK1343), so comparing against an old `std` needs that commit's compiler too.
7. Perf gate lines:
   - Fact: Performance gate | `scripts/perfgate.nika` leaves each built program in `target/perfgate/bin/` and its project in `target/perfgate/<row>/`; rebuild a copy with `CARGO_PROFILE_PERF_STRIP=none` to get symbols for callgrind.
   - Fact: Performance gate | `fannkuch-redux-v3` x86 counted 24,862,645 at c1e6ac2c40 against a baseline of 23,270,516, with 98.6 % in the inlined `fannkuch` loop (2026-12-24).
   - Fact: Performance gate | That loop keeps overflow-check branches on `flips` and `left` at c1e6ac2c40; whether they explain the gap to the baseline is unverified (2026-12-24).
