1. **Most turns and time:** waiting on real Kani runs, which take 35 to 60 s per program and 7.6 minutes for the 33-program sample. Before that, it took a round to find how `nikaia test --kani` names its places (the sha256 tag of the project root) so the driver could read the emitted Rust and its report lines. Getting the driver past the raw-sinks checks (`is_below`, `is_operand`, `fs::Root::Dir`) took two `check` rounds.
2. **What I looked up that the brief could have handed me:**
   - the place layout (`test-places/<16 hex>/0-NAME/project/target/nikaia/gen/program_test/program_test.rs`);
   - how `project_drive_cargo_kani` calls `cargo kani` (it honours `CARGO`, terse output);
   - the steps in `suite.yml` that download and unpack the artifact and pin rustc;
   - the Kani install and cache block already in `nikaia.yml` (`unsafe_kani`).
3. **Checks:**
   - Useful: `check` and `fmt` on the driver; the new test with real Kani and with the stub; one existing `--kani` test; the 4-program and 33-program samples; YAML parse; pre-push.
   - Partly wasted: three grep passes through the E0271 output where one saved file would have done; the first `--out /dev/stdout` try.
4. **Biggest saver:** a builder.md line saying `target/fast/nikaia` may be older than HEAD, and that the binary in `target/bins/<HEAD>` is the one to use.
5. **What the issue lacked:**
   - `knowledge: Kani | nikaia test --kani writes each program's Kani-mode Rust to <cache>/test-places/<sha256(canonical root)[0..16]>/0-NAME/project/target/nikaia/gen/program_test/program_test.rs, with its report as // unwound / // not harnessed comments.`
   - `broke I9`: recording the first full run's time and counts needs a dispatch on GitHub Actions, which no builder can do.
   - `rules-gap`: the per-program Kani cost (about 14 s), which the shard count depends on.
6. **Traps the next builder will meet:**
   - `Fact: Kani | The order of Kani's "Failed Checks" lines changes between runs, so sort them before quoting one in an expected output.`
   - `Fact: Kani | Kani-mode loops over untyped range literals (`for i in 0..<20000` pushing into Vec[i64]) fail with rustc E0271, because kani::loop_invariant fixes the range as i32 (2026-12-19, fbc33698).`
   - `Fact: Core | target/fast/nikaia can be older than HEAD; check target/bins/<sha> before trusting a probe.`
7. **For the next builder in this area:**
   - `Fact: CI and caches | The Kani job is main-checks.yml `kani`: 16 shards of `nikaia run tools/kani.nika -- --shard K/16`, reusing the artifact release-build-x64, Kani 0.68.0 cached by version.`
   - `Fact: CI and caches | Measured on 4 cores (2026-12-19, fbc33698): `tools/kani.nika -- --shard 7/116` (33 programs) took 456 s. Of those, 22 proved, 8 had no crate, 2 failed on E0271 and 1 had harnesses; the projection is about 14.5 h for all 3729 programs.`
