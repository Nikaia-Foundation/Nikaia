1. **Most cost:** working out how pass 1 and pass 2 of the prover pass ParamSinks and preconditions to callers (`raw_sink_part`, `prover_call_precondition`, `check_claim_refused`). I had to see why the old binary drew NK1300 at the assert instead of NK1308 at the call. A context compaction mid-run also cost turns. Right after it I began a refactor of `stated` from a bool to a String that was never verified; its script stopped before writing anything and I dropped it.
2. **Looked up:** ADR-raw-sinks-1 D2, D4, D6 and D7. Also #2366's test `a_pub_parameter_at_a_raw_sink_is_from_outside`, and the warn handling in `project_check.nika` (`raw_sink_unchecked_notes`). The brief could have named `prover_walk.nika` `raw_sink_part` / `raw_sink_through` and `prover_call_precondition` as the place to change.
3. **Checks run:**
   - Probes on the old binary (a1, a2, b, c), then one cycle (lower-std, build, lower-std).
   - The same probes on the new binary, the two new tests with `--both-settings`, and the fails-before run on the old binary.
   - About 195 tests: six filters plus the 34 other NK1300/NK1308 `.stderr` tests, then pre-push with expectations.
   - Wasted: the 34 one-by-one runs were mostly safety (all green), and one failed `probe.nika --file` call on a scratch path.
4. **One change:** builder.md should say that `scripts/probe.nika --file` only takes repository paths, so a scratch program runs as `target/fast/nikaia run X.nika -- ARG`.
5. **What the issue lacked:**
   - `knowledge: Core | before this fix, a pub function's own assert on a parameter is checked at each call as an NK1300 precondition ("one call does not prove it"), not as a raw sink.`
   - `rules-gap`: the issue did not say what a literal caller should give (D2 says it builds), nor what `raw-sinks = "warn"` should do with a stated precondition. I chose to refuse it under warn too, since no run-time check stands in for it.
6. Fact: Core | `nikaia run FILE.nika ARG` needs `--` before the program's arguments, and `scripts/probe.nika --file` refuses a path outside the repository.
   Fact: Lowering | a new `pub fn` in `prover_walk.nika` that `project_check` uses adds its name to the `pub use` line in `lowered.rs` and changes `LOWERED_DIGEST`, so `lowered.rs` belongs in `Files:`.
7. Fact: Raw sinks | the key files are `prover_walk.nika` (`raw_sink_part`, `raw_sink_through`, `raw_sink_unchecked_notes`, `prover_call_precondition`), `prover_claims.nika` (`ParamSink`) and `project_check.nika` (the warn handling), and the tests are `tests/compiler/tests/a_pub_*raw_sink*` (2026-12-12, 58022ab6).
