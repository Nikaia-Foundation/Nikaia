1. **Cost:** about seven `lower-std`/build cycles of 6-10 minutes each, since any change to `bounds_walk.nika` re-proves std. One was lost to a type refusal (NK1103), one to a parse error. An hour went on a timing loop that hit its limit, and the interruption lost the last cycle.
2. **Looked up:** that claims are answered by `prover_state.nika`/`prover_walk.nika`, not the bounds walk; ADR-359's *Not decided here* (recursion in a summary); how `ensures` facts reach a question (`bounding_ensured`, `bounding_found_axioms`).
3. **Checks:** useful were the small `--bounds` probes, the `.bounds` tests (they caught a lost SIMD proof) and the diff of the lowered files. Wasted: `lower-std --bounds --asserts` old against new (19 minutes, no difference, though three proofs were lost in `packages/logic` and the std runtime), a `--bounds-trace` run for a file it does not cover, and timing `check --bounds` on compiler files.
4. **One change:** have the brief say to parse and type-check a changed `bounds_*.nika` before the cycle, and name a measuring file that finishes.
5. **Issue lacked:**
   - `wrong I7`: the rounds do keep `down`'s bound; its assert fails because the claim prover never reads it.
   - `broke I9`: item 1's test cannot pass by changing the one file named under *Files*.
   - `rules-gap`: the named known test was not on `develop` when the run began.
   - `rules-gap`: the limit named a measurement that does not finish in reasonable time.
6. **Traps:**
   - Fact: Prover | An `assert` is answered by the claim prover (`prover_state.nika`), which never sees what `bounds_returns` finds, so probe a found relation with an index (`xs[k]`), not an `assert`.
   - Fact: Prover | `lower-std --bounds` leaves out `packages/logic` and the std runtime; a proof lost there shows as a diff in their lowered files or with `check --bounds` on the file.
   - Fact: Prover | `walk.axioms` outlives branches, so a fact that holds on one path only goes into `BoundsFacts`, or is keyed to its call through `walk.called` and `facts.ran`.
7. **Next builder:**
   - Fact: Ledger and bounds proofs | Key places in `bounds_walk.nika`: `bounds_returns` (the rounds), `bounding_found_axioms` (relations at a call), `bounding_known_of` (what a question is handed), `bounding_calls_returned` (which calls have returned).
   - Fact: Ledger and bounds proofs | Measure with callgrind on `check --bounds scripts/gate.nika`: 863,206,612 Ir at b84a53ca93, 863,742,324 on #4790's draft (2026-12-23).
   - Fact: Ledger and bounds proofs | `check --bounds` on `bounds_basic.nika` took 844 s at b84a53ca93 and 658 s on #4790's draft (wall time, one run each, 2026-12-23), too slow for callgrind.
