1. **Most turns:** tracing why D18 judged the call's whole value. The issue's suspected cause (`OutsideProof::operand_proved`) does not exist. I had to read `raw_sink_option_start`, `raw_sink_first_part`, `ProverOutside` and the `prove_outside` rounds before I found the real cause. Running out of context in the middle of the edits also cost a re-read.
2. **Looked up:**
   - ADR-raw-sinks-1 D14/D18 items 1 and 4.
   - Where `ProverOutside` is computed (`prover_calls.nika`) and where its rounds settle (`prove_run.nika`).
   - The helpers `outside_source_named`, `raw_sink_dir` and `path_through_clone`.
   - The test template `an_argument_of_process_run_is_a_raw_sink.nika`.
3. **Checks:**
   - Run: the probe on the old and new binaries; the new test on both, failing on the old one; the test filters raw_sink, outside, untrusted, option, prover, proved, root and join, all in both settings; pre-push; one cycle plus the fixpoint build.
   - Wasted: the first `$NIKAIA_OLD run` of the test file, which `nikaia run` refuses for a test program. The test filters overlap a lot, so proved/root/join added little.
4. **One change:** for every NK1308/D18 issue, the brief should name `raw_sink_option_start`, `raw_sink_first_part` and `ProverOutside` (`prover_calls.nika`) as the entry points. A Facts section "Raw sinks" holding them would do it.
5. **What the issue lacked:**
   - `wrong I7`: it named `OutsideProof::operand_proved`, which does not exist. The cause is that `raw_sink_option_start` gives no start for a call to a program function.
   - `knowledge: Raw sinks | ProverOutside is recomputed in rounds in prove_run.nika::prove_outside, and any new per-function fact must be copied from the first read and added to `settled``.
6. **Traps:**
   - Fact: Core | A test program in tests/compiler/tests is run with `nikaia test --project tests/compiler --filter NAME`, never `nikaia run FILE`, which refuses it.
   - Fact: Raw sinks | scripts/commit.nika already draws 12 NK1308 warnings (`raw-sinks = "warn"`), so a warning printed during the commit is not caused by your change.
7. **Same work area:**
   - Fact: Raw sinks | The D18 start of a `process::run` argument is read by `raw_sink_option_start` (prover_walk.nika). A call to a program function starts where `ProverOutside::start_of` says, which `prover_start` in prover_calls.nika computes (commit 77430ecc, 2026-12-01).
   - Fact: Raw sinks | The quick regression set is `nikaia test --both-settings --project tests/compiler --filter raw_sink` (14 tests), plus the filters `outside` (48) and `option` (78), all ok at 77430ecc on 2026-12-01.
