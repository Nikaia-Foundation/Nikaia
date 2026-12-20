1. **What cost the most:** fitting the test programs to the checker, one refusal after another: NK2605 (a helper calling `wait()` needs `throws`), NK1350 (a last-use `.clone()`), NK1301 (`.to_string()` on a view), NK1102 (a view in a list), and NK1308 (the pid as a raw sink). After those, the build and `lower-std` fixpoint cycle cost the most time.
2. **What I looked up that the brief could have handed me:**
   - How the emitter passes options: in signature order, with `trusted` dropped under provenance.
   - Where the raw-sink checks are keyed: `prover_raw_sink` in `prover_walk.nika`.
   - That NK1286 is in `check_arith.nika` and lists its callees by name.
   - The ADR-243 D11 text itself.
3. **Checks:**
   - Ran: the old-binary probes, `cargo check`, the build and `lower-std` cycle twice, the four new tests with `--both-settings` and on the old binary, the eight existing process tests, the `process::` unit tests, clippy, fmt and pre-push.
   - Wasted: about one build round, because the NK1308 shape in the test showed up only after the build.
4. **One change:** builder.md could tell a builder writing a test that calls `process::*` to guard each value it passes on to an argument with `process::is_operand` (or a literal) from the start.
5. **What the issue lacked:**
   - `broke I4`: it names #557, #125 and #2723 without a `Needs`/`Part of` line.
   - `knowledge: Lowering | a std signature's options reach the Rust function in signature order, so new options are appended there and in std.contracts together.`
   - `rules-gap`: no rule asks the issue to say whether `spawn`'s program should become a raw sink like `run`'s; I left it open.
6. Traps:
   - `Fact: Core | Under provenance, \`trusted\` is dropped at emission, so a Rust std function's parameters are the signature's minus \`trusted\`.`
   - `Fact: Lowering | A std enum that gains a String-holding variant loses \`copies\` in std.contracts and \`Copy\` in Rust, so every by-value use of it must be checked.`
   - `Fact: Slices | A variant holding a String of its own needs owned text (an f-string); \`let t: String = "x"\` still draws NK1106 despite NK1106's help.`
   - `Fact: Core | A test that passes a value on to a \`process::\` argument draws NK1308 unless the value is a literal or guarded by \`process::is_operand\`.`
7. Work area:
   - `Fact: Raw sinks | A new sink is one \`callee ==\` branch in \`prover_raw_sink\` (prover_walk.nika) returning a ParamSink keyed by operation, such as \`untrusted-paths-write\` (2026-11-22, ddda41e5).`
   - `Fact: Raw sinks | Under \`raw-sinks = "warn"\`, \`Stream::File\`'s refusal is not kept for a check when the program runs, unlike fs calls under \`Root::Anywhere\` (2026-11-22, ddda41e5).`
