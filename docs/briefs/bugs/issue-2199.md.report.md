Result: done
Files: crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_out.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_out.rs tests/compiler/tests/abort_a_panic_in_a_task_body_names_its_line.nika tests/compiler/tests/abort_a_panic_in_a_task_body_names_its_line.stdout tests/compiler/tests/abort_a_panic_in_a_task_body_names_its_line.stderr
Commit: emitter: a task's or an async group's body keeps its source map when wrapped, so a panic in it names its .nika line
Body: Reproduced on develop 7bf83a9c6: the issue probe printed `thread 'main' panicked at .../main.rs:16:9`, and the generated `__NIKAIA_PLACES` table had no row for Rust lines 15-16; ADR-300 D1/D2/D9 want `main.nika:8: a task stopped: attempt to divide by zero`. Cause traced (suspicion confirmed): `emit_core_args.nika` emit_async_task and emit_async_group wrapped the body as `let text = body.buf.clone(); body = EmitOut::empty(); body.push(f"...{text}...")` (fell, bound, started, the gate) and then wrote `{body.buf}` into `out.push`, which dropped `body.entries`. Fix: new `EmitOut::push_around(text, marker, inner)` (emit_out.nika) writes `text` with `inner`'s text and its map entries, moved to their new offset, in place of a marker word (`emit_async_body_mark`). Every wrap and final push of both functions goes through it. Also fixed in the same shape: a multi-line closure task (`async fn() { ... }`, with and without `catch`) and a task inside an `async { ... }` block, which printed main.rs lines too and now print `main.nika:N: a task stopped` (an uncaught one says `the task crashed at main.nika:N`).
Fixes: #2199
Pushed: local a01e3de400dc65c161c731b480b2c20f8b72f77f
Tests: new abort_a_panic_in_a_task_body_names_its_line (--both-settings) green; on $NIKAIA_OLD it printed `main.rs:18:9`, `main.rs:29:9`, `main.rs:40:13` panics instead of the three `a task stopped` lines (failed before); `nikaia test --both-settings --filter` task (63), async (121), locks_ (8), poison (7), supervised (3), crossing (4), net_serve (1), all passed; lower-std fixpoint: second build + lower-std left the lowered files byte-identical; cargo fmt, clippy -D warnings, pre-push run
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Panics in tasks name their Nikaia line: a panic on a later line of a task's body (a lambda the task passes on, a closure task, a task inside `async { … }`) now prints `file.nika:N: a task stopped: …` rather than the generated Rust line, since the emitter keeps the body's source map when it wraps the body in the task's closure (#2199).
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 560M, / 11G free, no new cache entry over 100 MB)
Reviewed: d4b5967d6267c1bdc0ba689e335dfaab7a34a88444aefda32ff6579948d73e25
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
