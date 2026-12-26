1. **Cost:** two build cycles. The first waited out a 10-minute foreground poll I should not have started. The second was needed because `process::Exit` and `throw error` failed for causes that only showed after the first build.
2. **Looked up:** how a child's error crosses to the supervisor (`STD_CROSSING`, `crossed` in `tasks.rs`), `holds`/`opened` in `error.rs`, ADR-345 D2, ADR-346 D7, ADR-351 D5, and where a `catch` is written (`emit_core_flow.nika`).
3. **Checks:** about 50 probe programs on old and new binaries, `test --known`, seven `tests/compiler` filters at both settings, `tests/language` supervis, clippy, fmt, pre-push, `lower-std` fixpoint. Wasted: a `nikaia-std --lib` run that held 0 tests, `test --details` without `--known`, and probes run beside the test run, which may have caused the one unexplained failure.
4. **One change:** builder.md should say to read the runtime path of the value (here `Handed.itself`) before the first build, not only the emitter; that would have saved the second cycle.
5. **Issue:**
   - `wrong I7`: a function of its own that `throws` does not help for the probe's own `process::Exit` (exit 3, arm not taken).
   - `broke I7`: the emitter function was left unknown; grepping `Stopped::Handed` finds it in `emit_core_flow.nika`.
   - `knowledge: Lowering and lower-std | A supervised child's error reaches a catch arm as itself only if its type is in STD_CROSSING (tasks.rs) or registered by main; otherwise only its message and codes cross.`
6. **Traps:**
   - `Fact: Probes | A before-run of an old binary after a change to crates/nikaia-std needs NIKAIA_SYSROOT on a git archive HEAD copy, or it fails for the changed std and not for the defect.`
   - `Fact: Core | nikaia test and pre-push rewrite the toolchain line of nikaia.lock files (tests/compiler, tests/language, packages/db, packages/json) when the local rustc differs; restore them before the commit.`
7. **Same area:**
   - `Fact: Catch and fatal errors | Key files: emit_core_flow.nika (passing arms, fatal_passing, fatal_taken), emit_core_match.nika (match over a sum or a box), throws.nika (fatal_named), check_may_fail.nika (NK2605), error.rs (holds, opened).`
   - `Fact: Catch and fatal errors | Measure with nikaia test --both-settings --project tests/compiler --filter catch: 90 passed on 2026-12-26, in the tree committed as f1cbcf16.`
   - `Fact: Catch and fatal errors | Still open on 2026-12-26 at f1cbcf16: a plain catch over a method call swallows a fatal error, and an A | B arm over an error sum is NK1343.`
