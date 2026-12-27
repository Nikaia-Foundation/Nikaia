1. **Most turns:** tracing the cause. The issue pointed at `comptime_bundle.nika` / `CheckWall::DidNotBuild`. The real path was `ComptimeDriven::NotLowered`, through the Rust host's `.ok()` in `comptime_run.rs`. Following the wrong lead, plus reading `check_buildtime.nika` (`walls_a_refusal_explains`), took most of the first context.
2. **Looked up:**
   - `diagnostics::render_refusal`, `refusal_at` and ADR-171 D2, the shape of a codeless refusal finding.
   - That `comptime_run::Computed` is the same type as `CheckComputed`, re-exported.
   - How the `ComptimeComputeHost` trait maps onto `ComputeHost` and `LowerHost`.
3. **Checks run:**
   - Run and useful: the probes on old and new binaries, the build cycle, the new test on both settings, the test on the old binary, `--filter comptime`, fmt, clippy and pre-push.
   - Wasted: `cargo test --lib comptime_run::` (0 tests in that module), the first `--bless` run (a refused program needs `--bless-stderr`), and an attempt with `scripts/probe.nika --file` on a scratchpad path.
4. **One change:** builder.md should say that a refused program's expected output is recorded with `nikaia test --bless-stderr`, not `--bless`.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause (`comptime_bundle` / `DidNotBuild`) was false. The cause was the host dropping the emitter's `EmitRefused` with `.ok()` in `lowered_alone` / `lowered_units`.
   - `knowledge: Lowering | A Rust adapter calling a new trait method of a lowered .nika file compiles only after the old binary's lower-std has written it.`
6. Traps the next builder will meet:
   - `Fact: Core | A test program that must be refused is blessed with nikaia test --filter NAME --bless-stderr; plain --bless refuses to write its .stderr.`
   - `Fact: Core | scripts/probe.nika --file accepts only paths below the working directory; run a scratchpad probe with target/fast/nikaia run FILE from its directory.`
   - `Fact: Lowering | A Rust host's .ok() on an emit_* Result throws away the EmitRefused; diagnostics::refusal_at(&error) gets its byte and message back.`
7. For the build-time values area:
   - `Fact: Build-time values | comptime_tree.nika comptime_driven lowers the sub-program through the Rust host ComputeHost in crates/nikaia/src/comptime_run.rs (lowered_alone, lowered_units); a refusal there now reaches the checker as CheckComputed::Refused (2026-11-22, 6a790ae8).`
   - `Fact: Build-time values | check_buildtime.nika walls_a_refusal_explains drops the COMPTIME_NOT_LOWERED NK1127 when another error exists, but only errors the checker produced (2026-11-22, 6a790ae8).`
