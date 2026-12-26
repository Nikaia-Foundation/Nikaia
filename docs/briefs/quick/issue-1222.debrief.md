1. **Cost:** three build and `lower-std` cycles. The second was for the missing `error: ` prefix, the third for my needless `.clone()` (NK1350). Finding a program that reaches `at: -1` took two rounds of probes.
2. **Looked up:** where `flow.statement` becomes `-1` (`EmitFlow::plain()`, `emit_kinds.nika`), who prints a refusal (`modules_emit_reading`, `modules.nika`), what `nikaia test` counts as a refusal (`is_refusal`, `project_tests.nika`), and grammar syntax for the probe. No ADR was needed.
3. **Checks:** the new test (old and new binary), the async, grammar and dsl filters, clippy, `cargo fmt`, and pre-push twice (995 expectations).
   - Wasted: the first filter round (with `--skip`) printed no results; `cargo test --lib modules::` matched 0 tests; the `template` filter printed no result in either round; `--bless` alone wrote nothing.
   - Not rerun after the last edit: clippy and `--both-settings`.
4. **One change:** have `builder.md` run `scripts/warnings.nika` on the changed `.nika` files before the build cycle; that would have saved the third cycle.
5. **Issue lacked** (I5 judged from `builder.md`'s wording; I did not open `docs/issues.md`):
   - `broke I5`: no runnable probe, only "any emit refusal built with `at: -1`".
   - `knowledge: Core | A refusal with no position went out without "error: ", so nikaia test took it for a rustc failure.`
6. **Traps:**
   - `Fact: Core | A new test that expects a refusal is recorded with nikaia test --filter NAME --bless-stderr; --bless alone writes no .stderr.`
   - `Fact: Core | A .clone() passed to a host method that only borrows its argument draws NK1350 and turns pre-push's warnings check red.`
7. **Next builder** (new topic, Emitter refusals):
   - `Fact: Emitter refusals | An EmitRefused takes its position from flow.refused_at() (emit_kinds.nika), never from flow.statement, which is -1 under EmitFlow::plain() (da9201d8, 2026-12-23).`
   - `Fact: Emitter refusals | A dsl sql { a } eod as a fold's start value reaches a refusal with no position; in an action or a lambda body it gets one (d8b9842f0c, 2026-12-23).`
