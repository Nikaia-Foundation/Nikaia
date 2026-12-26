1. **Most cost:** tracing the lost `again[0]` proof. Each probe needed a 10+ minute `lower-std` and build, three cycles in all. The first `eprintln` failed with NK2605 because it needs `catch {}`, and the first guessed fix (`fresh`) was not the cause. Waiting on background cycles without a clean wake-up also cost turns, and the context reset lost the inlined issue text.
2. **Looked up:**
   - What item 3 means (48 facts asked once, not 32): I found it only in an old `run2.report.md`.
   - Which ADR "D32" belongs to: ADR-285, not prover-graph-v1.
   - That `BoundsReturns.filled` holds both what is asked and what is proved.
   - How to make a debug print infallible (`catch {}`).
3. **Checks:**
   - Useful: the cycles, `pre-push`, the `lower-std --bounds` figures, the logic `sv_simplex` figures, the cold callgrind of `drive.nika`, and the t2/t4 probes.
   - Wasted: the build of item 3, and its backout. The earlier run had already measured +16.9 %; one callgrind of a two-line change would have settled it.
   - Wasted: re-running `lower-std` with `NIKAIA_NO_CACHE` to "restore" the proofs book. The new book was correct.
4. **One change:** the brief should carry each earlier run's `Needs:`/`Deviation:` lines for the same issue verbatim. This time that is "item 3 = `most_facts` 48 asked once, +16.9 %; measure before building".
5. **What the issue lacked:**
   - `broke I5`: item 3 named no stop threshold or measure command, though a cost was already known.
   - `knowledge: Ledger and bounds proofs | in bounding_returns_round a fixed length is found only when its measure is asked as filled, so a round that keeps a fixed claim must ask it again`
   - `rules-gap`: "remove the cap" items do not say which loop is driven by the assumed set (the asked set and the proved set are one field).
6. Facts:
   - `Fact: Core | eprintln in a compiler .nika can fail (NK2605); a temporary debug print is written eprintln(f"...") catch {}`
   - `Fact: Ledger and bounds proofs | two binaries with the same WALK_VERSION major share cached walk records; time or compare them only with NIKAIA_NO_CACHE=1 and a fresh XDG_CACHE_HOME`
   - `Fact: Ledger and bounds proofs | lower-std rewrites nikaia.proofs (compiler and std runtime) to the asks of the current walk; a large deletion-only diff after a walk change is expected and committed`
7. Work-area facts:
   - `Fact: Ledger and bounds proofs | 2026-12-21, 93fd0ca2e: lower-std --bounds --asserts gives 4815/5706 indexes and 2212/3184 ops; packages/logic check --bounds src/sv_simplex.nika gives 1383/2799 and 830/1506`
   - `Fact: Ledger and bounds proofs | 2026-12-21, 93fd0ca2e: cold callgrind of check --bounds scripts/drive.nika (fast, NIKAIA_NO_CACHE=1, fresh XDG_CACHE_HOME, io-method blocking) is 38,078,714,549 Ir; with most_facts 48 asked once it is 45,707,630,967 (+20.0 %)`
   - `Fact: Ledger and bounds proofs | the returns rounds are bounds_returns, bounding_returns_kept and bounding_returns_round in bounds_walk.nika (~18380-19100); the derived settle is derived_settle in bounds_derived.nika plus the settle loop in bounds_proven.nika`
