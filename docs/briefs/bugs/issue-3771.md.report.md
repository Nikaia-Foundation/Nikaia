Result: done
Files: crates/nikaia-std/src/index.rs docs/generated-code.md tests/compiler/tests/a_coalesce_reads_each_kind_of_option.nika tests/compiler/tests/a_coalesce_reads_each_kind_of_option.stdout
Commit: A `??` at opt-level 0 costs a match, not index::or's call chain (-10 Ir a read, -31 to a view)
Body: The extra cost at opt-level 0 came from the call chain that a program's own crate instantiates from std's generic helper (index::or, then Or::or, then copied or map, then unwrap_or_else, then the closure), not from a type the emitter lacks. index::or and every Or impl are now #[inline(always)] and written as a `match`. One-file callgrind kernel, 10^6 turns, rustc 1.100.1, overflow checks on, opt-level 0, Ir a turn: Option<i64> went from 51.3 to 41.3 (plain match 33.3), and a view read through Option<&T> from 84 to 53 (plain 46.3). At opt-level 3, LLVM folds all three forms into one function (ICF). The emitter is unchanged, and the #3808 decision to keep the helper because the fact is missing still holds. The new test pins each Or shape's answer.
Fixes: #3771
Tests: a_coalesce_reads_each_kind_of_option --both-settings ok; tests/compiler --filter coalesce 51 passed; cargo clippy -p nikaia-std -D warnings clean; cargo test -p nikaia-std --lib index:: ok; pre-push green (expectations 990)
Gate: green
Deviation: the fix is in std's Rust (index.rs), not the emitter, because the cost was the helper's opt-level-0 call chain; the test pins behaviour only, since nikaia test cannot check a cost, and the figures are in docs/generated-code.md
Found: none
Needs: none
Changelog: Faster `??` at opt-level 0: `index::or` and its `Or` impls are inlined matches (-10 instructions a read, -31 for a view)
Issue: wrong I7: the suspected cause (the emitter is not given the option's type, emit_core_flow.nika's `??` arm) is not what costs; a callgrind kernel shows the gap is index::or's generic call chain at opt-level 0, removed in std with no emitter fact
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.5G, / 11G free)
Reviewed: b46da24ba8be431f4f9e90d13256d0e0b19d023e1d1ca8896db2fd140a890929
Pushed: local 64b304ac23561ce612bdfcc953df8aa686bdeb5c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
