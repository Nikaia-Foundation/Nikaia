1. **Cost:** I have no turn counts, because my context was compacted. From my summary, the likely largest costs were re-proving std after each `bounds_*.nika` change, correcting reasons the census showed to be wrong (a literal called "a fixed index", `walk.pass += 1` naming a claim on `walk.trace`), and re-recording 40 expectations.
2. **Looked up:** where dropped claims are lost (`Derived.answers`, `entry`, `foreign`, `across`), how kept walks are keyed, and how a refusal gets through `bounds.rs` to the report.
3. **Checks:** the three new tests (failing on the old binary, passing on the new), `prove_derived_precondition`, `an_index_reached_by_outside`, 36 `it` tests, clippy, `unproved --check` (compiler tree "fell", baseline not refreshed), pre-push (`derived` skipped), and the census. `workgate.nika` was wasted: it stopped with `no log target/work.log`. I compared work logs for one file (`check scripts/gate.nika`) instead, and they were identical, so "the walk's cost must not rise" is shown only there.
4. **One change:** have the brief order the census right after the first working build, before any expectation is blessed, since it exposes wrong reason texts.
5. **Issue lacked:**
   - `rules-gap`: it did not say that a site may have no failing call (103 of 339 rows: 77 with no claim proposed, 26 where the claims hold but do not suffice).
   - `knowledge: Ledger and bounds proofs | A refusal the walk finds reaches the --bounds report only through a tagged row in crates/nikaia/src/bounds.rs, so a new kind of row needs a change there.`
6. **Traps:**
   - Fact: Ledger and bounds proofs | Kept walks are keyed only by the `x` of `WALK_VERSION`, so a changed row format also needs a new `walk N` header in `crates/nikaia/src/bounds.rs`.
   - Fact: Core | `list.get(-1)` panics with "a count cannot be negative" instead of giving none, so guard a place that may be negative.
7. **Next builder:**
   - Fact: Ledger and bounds proofs | The reason for a parameter its callers do not prove is built in `bounds_callers.nika`, from the refusals `bounds_derived.nika` keeps (`derived_refused`, only rows with at most 8 failing calls).
   - Fact: Ledger and bounds proofs | Measure with `target/fast/nikaia lower-std --bounds`: 5581 of 6451 indexes proved (this run's census, 2026-12, before the last small fix; not re-counted at b6a4910d).
   - Fact: Ledger and bounds proofs | Of 339 rows blaming a parameter's callers, 236 have a failing call (186 at the first call, 50 through a chain) and 103 have none (same census, before the last small fix of b6a4910d).
