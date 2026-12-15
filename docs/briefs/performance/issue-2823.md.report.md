Result: done
Files: crates/nikaia-std/src/bigint.nika crates/nikaia-std/src/bigint.rs crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/check_takes.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/lowered/check_takes.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_num.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_simplex.rs docs/specification/adr/adr-text-reuse-1.md tests/compiler/tests/bigint_add_at_last_use.nika tests/compiler/tests/bigint_add_at_last_use.stdout tests/compiler/tests/tethers_narrate_consuming_twins.nika tests/compiler/tests/tethers_narrate_consuming_twins.stdout
Commit: BigInt add/sub/neg/abs work in a dead receiver's digits (ADR-text-reuse-1 D6)
Body: ADR D6 added; replaced_last_uses becomes consumed_last_uses (a last use of any method receiver; replace unchanged); checker marks bigint add/sub/neg/abs on a dead let, on x = x.m(..) (not from inside a lambda: a capture cannot be moved) and on a temporary; emitter maps them to add_own/sub_own/neg_own/abs_own (bigint.nika, absent from std.contracts so no program names them); --tethers narrates each. perf_bigint_spigot (opt-level 3, callgrind, memcheck): Ir 29,799,275 -> 27,515,797 (-7.7 %), allocs 20,974 -> 18,083 (-13.8 %), same output. packages/logic an_lra_pivot_past_i64_resumes_in_bigint: Ir 15,555,797 -> 15,468,242 (-0.6 %), allocs 35,744 -> 35,244.
Fixes: #2823
Tests: bigint_add_at_last_use (green on old and new binary, incl. a lambda case that Rust refused before the guard), tethers_narrate_consuming_twins, tethers_narrate_gives_and_reuses, text_replace_*, a_replaced_text_is_its_own, lsp_inlay_hints, bigint_*, perf_bigint_* (17 green, --both-settings); logic an_lra_pivot_past_i64 green; clippy, fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: BigInt arithmetic reuses a dead operand's digits: add, sub, neg and abs on a BigInt not read again (x = x.add(y), let y = a.sub(b) with a dead, a temporary) work in its buffer; --tethers narrates "add works in the buffer of acc" (ADR-text-reuse-1 D6); the spigot benchmark runs 7.7 % fewer instructions and 13.8 % fewer allocations
Issue: met I1-I13; the closure capture case (a twin inside a lambda moving a captured name) was not named in To build
Owner: none
Comment: none
Friction: a temporary made by a type-path call (bigint::BigInt::of(0).add(b)) narrates "the call before it made", since dotted_path gives no name for a path through a type
Disk freed: 13 MB of scratch builds; target/nikaia-project-tests 1.8G, / 11G free (74 % used), no new cache entry over 100 MB
Reviewed: 05070ce01fc90810b16b1bde03f779819e98bb23b24b4d0c43b133b562215c81
Pushed: local 234e6689404fc477260b408a0d93287031acb635
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
