Result: done
Files: crates/nikaia-std/src/bigint.nika crates/nikaia-std/src/compiler/check_access.nika crates/nikaia-std/src/compiler/check_attributes.nika crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/ledger.nika crates/nikaia-std/src/compiler/ledger_items.nika crates/nikaia-std/src/compiler/ledger_text.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_access.rs crates/nikaia-std/src/compiler/lowered/check_attributes.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered/ledger.rs crates/nikaia-std/src/compiler/lowered/ledger_items.rs crates/nikaia-std/src/compiler/lowered/ledger_text.rs crates/nikaia-std/src/compiler/lowered/ty.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/compiler/ty.nika crates/nikaia-std/std.contracts crates/nikaia/tests/it/contracts.rs tests/compiler/tests/bigint_twin_not_nameable.nika tests/compiler/tests/bigint_twin_not_nameable.stderr tests/compiler/tests/twin_of_outside_std.nika tests/compiler/tests/twin_of_outside_std.stderr
Commit: BigInt's consuming twins carry @twin_of and no program names them (ADR-text-representation-v2 D6, D43)
Body: `@twin_of("add")` before add_own/sub_own/neg_own/abs_own; the ledger keeps it as `twin_of = "add"` and the reader links it to the target's derived `FnContract.twin`; checker (`check_core_method_consumes`) and emitter (`emit_call_consuming_twin`) read that instead of name lists; a method call to an entry with `twin_of` is NK1171 with a note naming `add`; `@twin_of` is NK1235 outside an impl method, with a wrong argument, naming no method of the type, without `keep self` or another arity, and always outside std (dropped for std by `check_access_inside_std`).
Fixes: #2837
Pushed: local bf3d91b77ccc3fb9d97d988c179d55b5793f5b49
Tests: tests/compiler bigint* and tethers_narrate_consuming_twins 10/10 ok --both-settings; new bigint_twin_not_nameable and twin_of_outside_std ok (before the fix: the first checked clean, the second drew NK1135 "no struct called `twin_of`", so both failed); it contracts:: 58 ok incl. the_shipped_std_ledger_agrees_with_its_nikaia_sources; clippy and pre-push green; emitted Rust of bigint_add_at_last_use still calls add_own/sub_own/neg_own/abs_own
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Consuming twins are std's own: `@twin_of` marks BigInt's add_own/sub_own/neg_own/abs_own, a program naming one gets NK1171 ("`add_own` is the lowering of `add`"), and the emitter picks the twin from the ledger, not from a name list.
Issue: complete
Owner: none
Comment: none
Friction: bootstrap of a new ledger key: the old binary embeds std.contracts and panics on `twin_of` ("unknown key `twin_of` on a fn"), so the first lower-std needed the four keys and attributes stripped plus a build first (strip, build, lower, build, restore, build, lower); three cycles lost before I saw that
Disk freed: cache target/nikaia-project-tests 2.1G kept (5.7G free on /), no new entry over 100 MB; scratch copy of the old binary removed
Reviewed: 9bc1e3038446a0135681ec1c89f39b95e0919e064c2bac347d833a24a58ffe98
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
