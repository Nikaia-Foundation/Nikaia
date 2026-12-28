Result: done
Files: crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/emit_core_leaves.nika crates/nikaia-compiler/src/emit_core_match.nika crates/nikaia-compiler/src/emit_core_reads.nika crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/emit_kinds.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/emit_core_leaves.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/lowered/emit_core_reads.rs crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered/emit_kinds.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/modules.nika crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_refusal_with_no_position_shows_its_message.nika tests/compiler/tests/a_refusal_with_no_position_shows_its_message.stderr
Commit: A refusal with no position is shown as its message, not a panic
Body: a refusal raised under `EmitFlow::plain()` (a `fold`'s start value, a rule option's default, a grammar guard) still carried `at: -1`, taken from `flow.statement`. `EmitFlow::refused_at()` answers `null` there; all 51 places that hand on a refusal's position from the flow use it, and it replaces `emit_async_at`. The other positions come from spans, or are `null`. `modules_emit_reading` puts `error: ` before a refusal with no position, which was printed bare and which `nikaia test` took for a rustc failure. No Rust written by hand.
Fixes: #1222
Tests: new a_refusal_with_no_position_shows_its_message (.stderr), fails on $NIKAIA_OLD with the PosOverflow panic, passes now; `--both-settings` ok on the build before the last edit (a needless `.clone()` removed), default setting ok on the final one. nikaia test --filter async 237 ok, grammar 148 ok, dsl 2 ok; pre-push green, expectations 995; lower-std run after the build; clippy clean before that last edit.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A refusal with no position is shown as its message. A form the compiler can't translate in a place that belongs to no statement, such as `dsl sql { a } eod` as the start value of a `fold`, stopped the compiler with "a source is at most 4 GiB"; it now prints `error: ` and the refusal (#1222).
Issue: broke I5: the probe named no program, only "any emit refusal built with `at: -1`"; one is `r:fold(N, dsl sql { a } eod, fn(a, _b) { a })`
Friction: none
Disk freed: none (target/nikaia-project-tests 4.3G, 20G free on /, no new entry over 100 MB)
Reviewed: 4fe752dff58e1db0b45f27734e95092c5bb79d0f3a6600d48c1322aad30c62f5
Pushed: local da9201d805c8d5ea643be245c788ab065b51cb33
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
