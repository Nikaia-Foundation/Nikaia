1. **Most cost:** the rustc From/Box errors in catch emission. A within call's catch was always boxed, and `else => throw error` into a sum did not compile. Finding the own-sum `.into()` path in `emit_core_flow.nika` took several full lower-std/build cycles. Second came the test pattern: a test cannot `nikaia run` its own file, so the stdin test had to be rewritten to write its child to `fs::scratch()`.
2. **Looked up:**
   - where `net::ReadFailed` and the emit_sums `From<ReadFailed>` live;
   - how contract options order against the `within` param (`connect_within(&at, d, None)`);
   - Duration syntax (`200.millis()`; `.milliseconds()` and `5.seconds()` do not exist);
   - options after `;`;
   - the scratch-child pattern in `io_standard_input_arrives_in_pieces.nika`.
3. **Checks:** builds, lower-std and its fixpoint, the 6 new tests plus 2 neighbouring ones with `--both-settings`, clippy, fmt, pre-push, and callgrind before and after.
   - Wasted: two build cycles to find test-syntax slips a probe would have shown, and one round on the stdin test before I learned the entry-point refusal.
4. **One change:** the brief should name the scratch-child test pattern and the Duration/options syntax under *Locations*, and should say "the issue probe needs `else => throw error` from a boxed catch; check it on HEAD first".
5. **What the issue lacked:**
   - `broke I5`: the probe's expected output depends on two catch defects that exist without `within` (handler value not wrapped in `Some` for `T?`; `throw error` from a Box into `Thrown<IoError>`). The issue did not check its probe's other parts on HEAD.
   - `knowledge: Lowering | a within call's catch is boxed unless the function's sum holds both io::IoError and task::TimedOut`.
   - `rules-gap`: no rule asks an issue to say how a test drives a child process for stdin or timing behaviour.
6. **Traps:**
   - Fact: Core | A test in tests/compiler cannot `nikaia run` its own file (not the entry point); write the child to fs::scratch(), compile it, then run it with `process::run("sh", [...]; dir:, within:)`.
   - Fact: Syntax gaps | Durations are `N.millis()`/`N.seconds()` on i64, and call options come after `;` (`net::connect(at; within: d)`); `write(x, within: d)` is a parse error.
7. **Facts for this work area:**
   - Fact: Async and external waits | Contract `(within)` entries are in crates/nikaia-std/std.contracts; Rust primitives `*_within` are in io.rs, net.rs, tls.rs and process.rs, all erroring with net::ReadFailed; the checker finds them by form via CheckFacts.within_calls (check_core_call.nika).
   - Fact: Async and external waits | callgrind on an io::lines() program over 20000 lines: 5,269,240 Ir at 5d99e91a3, 5,271,360 Ir at f0679b06 (+0.04 %), 2026-12-13.
