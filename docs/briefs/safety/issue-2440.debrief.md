1. **What cost the most:** waiting on the two build cycles, which took most of the wall time. In turns, it was finding out that a test program only compares stderr when a `.stderr` file already exists. My test passed with no stderr check, and `--bless` writes stderr only if you first create an empty `.stderr` file.
2. **What I looked up:** ADR-raw-sinks-1 D11, the text of `prover_raw_sink` and the `ProverScope` fields with the methods that copy them (`unknown`, `rebind`, `blind`). I also needed the model test `a_root_built_from_outside_is_a_raw_sink`. The brief could have named that test and the `ProverScope` file.
3. **Checks:** the probes (4 shapes), the fails-before run, the touched test programs, the fixpoint, clippy on `nikaia-std`, pre-push and the commit dry run. The only wasted one was `cargo test -p nikaia-std --lib prover`, which ran 0 tests.
4. **One change to save the most:** builder.md should say how a new test gets its expected stderr: `touch NAME.stderr`, then `nikaia test --filter NAME --bless`.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the `root_part` / `in_test` handling. The real cause was that the root was only recognised when written in the call, not when held in a variable.
   - `broke I5`: the Found named no variant that does warn. The inline `fs::Root::Dir(dir)` warns, which would have pointed straight at the cause.
6. Traps the next builder will meet:
   - Fact: Probes | A program test with no `.stderr` file does not compare stderr at all, so create an empty `NAME.stderr` before `--bless`, or a warning test passes with nothing checked.
   - Fact: Probes | The raw-sink prover (`prover_raw_sink`) recognises a root only when it is written in the call, or bound by a plain `let` (since #2440); a `let mut` root or a root passed as a parameter goes its own way.
   - Fact: Lowering and lower-std | `cargo test -p nikaia-std --lib prover` runs 0 tests, because the prover's lowered files have no unit tests; its tests are the `tests/compiler` programs.
