1. **Most turns or time:** finding where a let's inferred type reaches the prover. The checker's `whole_lets` in `check_core_stmt.nika` was filled only for whole, length, map or field types, so a bool let from a comparison never arrived. That was the second half of the cause; the issue named only `raw_sink_outside`. After that, the cold cycle plus the fixpoint build was the longest wait.
2. **What I looked up:**
   - how the prover's scope sets (`tainted`, `ints`) are rebound and blinded in `prover_scope.nika`;
   - that an enum shows in an f-hole only as `{o:?}`, because plain `{o}` is NK1201;
   - how `whole_lets` reaches `walk.state`.

   The brief could have named `whole_lets` and `check_core_stmt.nika` next to `prover_walk.nika`.
3. **Checks run:**
   - the probe matrix on the old binary, which showed fails-before for every shape at once;
   - one cycle and its fixpoint;
   - the new test with `--both-settings`;
   - `--filter raw_sink` (14 passed) and two raw-sink tests with `--both-settings`;
   - `cargo fmt`, `pre-push`, clippy on `nikaia-std`.

   Wasted: running `the_text_of_db_raw_is_a_raw_sink` and `a_pub_parameter_at_a_raw_sink_is_from_outside` on their own, since `--filter raw_sink` covered them again.
4. **One change that would save the most:** builder.md should say that `--filter <common stem>` runs a whole family of tests in one call. Use that instead of one call per test.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause named only `raw_sink_outside` in `prover_walk.nika`. The checker's `whole_lets` in `check_core_stmt.nika` also failed to record bool and enum lets.
   - `rules-gap`: the supervisor's enum scope sat only in a comment. It should have been a *To build* item with its own probe, plus the payload case (`Text(String)` must still warn).
6. Facts for every builder:
   - `Fact: Core | A let's inferred type reaches the prover only through the checker's whole_lets (check_core_stmt.nika, the inferred-let block), so a prover rule on a let's type also needs that block widened.`
   - `Fact: Lowering | An enum value in an f-hole must be written {o:?}; a plain {o} is NK1201, so probes and tests of enum parts use :?.`
7. Facts for the raw-sinks work area:
   - `Fact: Raw sinks | Key files: prover_walk.nika (raw_sink_part, raw_sink_outside, raw_sink_worded), prover_scope.nika (tainted, ints, worded), check_core_stmt.nika (whole_lets); tests are tests/compiler/tests/*raw_sink*, run with --filter raw_sink (14 programs, all pass at 2b3b891a, 2026-11-29).`
