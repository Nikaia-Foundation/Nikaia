1. **Most turns:** the sites the new taint refuses showed up one cycle at a time. When the new binary's `lower-std` refused a site, it wrote none of the changed lowered files, so each further prover fix needed `$S/old/nikaia lower-std` first. The new refusals in `scripts/solver.nika` and `scripts/tokenspeed.nika` surfaced only after I checked every script.
2. **Looked up:** where an index's guard becomes provable (`prover_outside_index`, `lin_term`, which needs `scope.ints`); how `prover_for` binds `enumerate` (it had no `0 <= k` fact); and the map exemption, which covered only a map variable (ADR-396 D4). That `.stderr` is blessed only when the file already exists.
3. **Checks run:** the probes on the old and new binary, the three cycles, the fixpoint, the new tests on both binaries, the outside/guard/enumerate filters, `drive_changed`, clippy, `prove::` unit tests (0 tests, wasted), pre-push. The `packages/*/src` file loop was killed at its time limit with no output (wasted). The `examples/` loop found nothing new.
4. **One change:** builder.md should say that a change that widens taint must run `check` on every `scripts/*.nika` and `lower-std` with the old binary before the first build. That would have shown all the refused sites in one pass.
5. **Issue lacked:**
   - `knowledge: Lowering | lower-std writes no lowered file when any .nika is refused, so a prover change that refuses compiler code is lowered with the pre-change binary first.`
   - `rules-gap`: the issue did not list the call sites the wider taint would refuse (`drive.nika`, `project_batch.nika`, `describe.nika`, `solver.nika`, `tokenspeed.nika`). A widening rule's issue could carry that list, found by a probe run.
   - `knowledge: Core | nikaia test --bless writes a .stderr only when one already exists; touch it first for a warning test.`
6. Traps for the next builder:
   - `Fact: Lowering | After a prover change that newly refuses compiler code, run lower-std with the saved old binary; the new binary's refusal leaves every lowered file unwritten.`
   - `Fact: Core | nikaia test --bless records .stderr only if the file exists; create it empty first.`
   - `Fact: Slices | A guard proves other[k] only when k is in scope.ints: a range index is, an enumerate index now is, a Vec[i64] element in a for is not.`
