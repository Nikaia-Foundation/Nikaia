Result: done
Files: crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_ops.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_ops.rs tests/compiler/tests/a_large_literal_reserve_is_a_count.nika tests/compiler/tests/a_large_literal_reserve_is_a_count.stdout tests/compiler/tests/a_large_literal_reserve_is_a_count.stops
Commit: A count written as a literal Rust cannot read as a usize goes through count::of
Body: emit_core_args left every literal-only count argument bare for Rust to infer as usize; a literal above i32 (written with its i64 suffix), a negative one (`xs.reserve(-5)`, also a rustc error before) or a subtraction now goes through `nikaia_std::count::of` like a variable (new `a_size_as_written` in emit_ops.nika); `xs.reserve(16)` stays bare, so std's lowered output is unchanged. Covers every count parameter of the general argument path, not only reserve.
Fixes: #4084
Tests: new a_large_literal_reserve_is_a_count (--both-settings) passes, fails on $NIKAIA_OLD with NK1343; tests/compiler filters reserve (9), count (94), repeat (7), capacity (1) green; `xs.reserve(-5)` now stops "a count cannot be negative: the count is -5"; pre-push green incl. expectations (978)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a count written as a literal above i32 or as a negative literal (`xs.reserve(1000000000000)`, `xs.reserve(-5)`) no longer stops the build with an internal compiler error; it is converted and checked as any count is.
Issue: complete
Friction: none
Disk freed: none (cache 433M, 48G free, no new entry over 100 MB)
Reviewed: 697e1f8940c7fccb24a69e8f3e1e987a59436eee895288df2dc01d3e8caa959c
Pushed: local 088b905bf215208fb008463d315aaf397ff9ea7b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
