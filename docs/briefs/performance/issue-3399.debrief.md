1. **Most cost:** waiting on callgrind. Each profile of one phase took 25–35 minutes. Two parallel runs hung silently in the files phase after logic's ledger, which lost about 50 minutes. Three build cycles, one per `WALK_VERSION` raise, cost about 10 minutes each.
2. **Looked up:** where `ledger panics` runs (`contracts/panics.rs` → `bounds.rs`); the arena's API in `packages/logic/src/prover_arena.nika` (`reads`, `variable_ids`, `counted`); that `String.contains(char)` exists; the pre-push `walk-version` and `derived` rules, which needed `cd packages/logic && nikaia build`.
3. **Checks:** useful were the cold `lower-std` timing, phase-only callgrind, pre-push, the `capped` tests, clippy and the fixpoint. Wasted were the two-package callgrind runs (hung), the first pre-push (red on walk-version) and the noisy second A/B std run.
4. **One change:** a facts line giving the exact phase-only callgrind recipe (`--instr-atstart=no`, switched on and dumped by watching the `NIKAIA_LOWER_TIMES` lines, killed after the dump). The first hour would have gone to the fixes instead.
5. **What the issue lacked:**
   - `broke I5`: the expected result is "a fifth of the instructions at 45d2736f" but gives only wall seconds, so there is no instruction figure to check against.
   - `rules-gap`: nothing asks a performance issue for a reference count per package (Ir of the phase at a named commit).
   - `knowledge: Measuring | the hotspot had moved after b91ad113e, to rules_capped_grown and name lookups in bounds_walk.nika, not rule walks`.
6. **Traps:**
   - Fact: Measuring | callgrind of a whole `lower-std` hangs silently (sleeping, load 0) in the files phase after a package's ledger, so dump and kill right after the phase you measure.
   - Fact: Lowering and lower-std | pre-push `walk-version` needs a `WALK_VERSION` raise (`y`) on every commit touching a bounds file, even a speed-only one, so plan one more cycle.
   - Fact: Lowering and lower-std | a change to `packages/logic/src` needs `cd packages/logic && nikaia build`, and its nikaia.derived, .contracts, .lock and .proofs go into the commit (pre-push `derived`).
7. **Next builder in Ledger and bounds proofs:**
   - Fact: Ledger and bounds proofs | measure one package's phase with `valgrind --tool=callgrind --instr-atstart=no BIN lower-std --sysroot COPY/crates`, with `NIKAIA_LOWER_TIMES=1` and a fresh `NIKAIA_LOWER_CACHE_SALT`; `callgrind_control -i on` after logic's first `ledger requires ended`, `-d` after the 2nd `ledger panics ended`.
   - Fact: Ledger and bounds proofs | logic's `ledger panics` was 428.6 G Ir at 81fa09b65 and 254.0 G at 439d1143a (2026-12-19); wall 24.8 s → about 15 s; std's is still about 34 s.
   - Fact: Ledger and bounds proofs | what is left in logic's 254 G (2026-12-19, 439d1143a): `proofs_normal` 47 G (`lg_copy` 19.7 G, logic_normal.nika), `bounding_nearest` 14 G (bounds_walk.nika), `walk.answers` SipHash 7 G, `walk_key_asked` source hashing 3.4 G (bounds.rs).
