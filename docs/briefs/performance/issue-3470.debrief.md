1. **What cost the most.** Getting the shape of the Nikaia code right in `brc.nika`. A `match` with a `process::exit(1)` arm drew NK1104, because exit does not end the path. The form I used next drew an "Unreachable call" warning, and tracing that into the emitter took about 5 turns. Two small type errors in the test cost 2 builds: NK1261 for a redundant `.clone()`, and NK1154 for a list mixing `String` and a view. Finding the cause itself was quick: one native run of lehuyduc showed the disagreement.
2. **What I looked up.** The input generator `gen` and where its binary lives (`target/brc-bench/target-cu16/release`). Where lehuyduc's source sits (`benches/brc/target/human/lehuyduc/main.cpp`). That `naive.rs` rounds a tie toward +infinity. That the `bench_brc_tsv` test already showed how to drive `--dry-run`.
3. **Checks.** Native and callgrind runs of lehuyduc: one with `--trace-children`, one without. All three builds run natively. The determinism check of `gen`. The `bench_brc_tsv` filter, the fails-before run of the old `brc.nika`, `fmt`, `pre-push`. Wasted: the first two test runs, each refused for one type error.
4. **One change.** Facts for the benchmarks lane should say: run the foreign program natively on the CI input size before suspecting valgrind. Both of the issue's hypotheses died on that one run.
5. **What the issue lacked.**
   - `wrong I7`: the cause it named (valgrind or the fork) was false; lehuyduc disagrees natively too.
   - `wrong I3`: it says `humans_agree` passed in that run, but `--tsv` never calls it.
   - `broke I9`: *Done when* needs a workflow dispatch on GitHub, which a builder cannot do.
   - `knowledge: Measuring | gen is seeded, so a disagreement at a given row count reproduces locally at once.`
6. Traps the next builder will meet too:
   - `Fact: Core | process::exit throws process::Exit and does not end the path, so code after it is still type-checked, and a nullable value is not narrowed after an `if x == null { process::exit(1) }`.`
   - `Fact: Core | In a throws function, a final match whose arms all return gets wrapped in Ok(..), and rustc warns "Unreachable call" (emit_function_body.nika, wrap).`
7. For the next builder in this area:
   - `Fact: Benchmarks | brc.nika --tsv --dry-run --dry-disagree A,B shows which rows the history keeps; its test is tests/compiler/tests/bench_brc_tsv_disagrees.nika (2026-12-08, 20e8b997).`
   - `Fact: Benchmarks | At 200000 rows, lehuyduc prints Zenxanmivik=-40.0/5.9/50.0 against naive's 6.0 (a 5.95 tie rounded down in floating point), natively and under callgrind, in every build (2026-12-08, 34bd932a8).`

`brc.nika`, the new test and the report changed on disk after my commit, and I did not check by whom.
