Result: done
Files: crates/nikaia-std/src/compiler/check_arm_leaves.nika crates/nikaia-std/src/compiler/check_arguments.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_arm_leaves.rs crates/nikaia-std/src/compiler/lowered/check_arguments.rs tests/compiler/tests/a_lent_tuple_kept_by_a_push_is_refused.nika tests/compiler/tests/a_lent_tuple_kept_by_a_push_is_refused.stderr tests/compiler/tests/a_clone_of_a_lent_tuple_is_kept.nika tests/compiler/tests/a_clone_of_a_lent_tuple_is_kept.stdout
Commit: A lent tuple kept by a push or a keeping parameter is refused with NK1102
Body: 416afe96 adds a_lent_tuple_kept (check_arm_leaves.nika, called from check_arguments.nika): a tuple a walk, `for` or `let` over a place lends, kept by `push` or a `keep` parameter, is refused NK1102 when a part does not copy; 60287316 (step 2, Part: #2754, found on the way) makes the `for` head copy a tuple whose parts all copy out of the view (`let pair = *pair;`), which also adds that line to the compiler's own lowered loops over copy tuples.
Fixes: #2754
Changelog: A tuple lent by a walk, `for` or `let` over a place and kept by `push` or a `keep` parameter is refused with NK1102 (write `.clone()`) instead of leaving rustc to refuse `&(_, Text)` as NK1343.
Reviewed: 19564b644fe3488dcfe6ceddc2a355d3b94dbd2d1fd14a0a39bcd3bcdb1f88c8
Pushed: local 416afe963de1665afd0f771cc459d2298d64a61e
Tests: new a_lent_tuple_kept_by_a_push_is_refused (5x NK1102; 5x NK1343 on unfixed 6f5941d5), a_clone_of_a_lent_tuple_is_kept (guard), a_lent_tuple_of_copies_is_kept_by_value (7 4; 3x NK1343 on unfixed) green --both-settings; filters tuple 78, loop 72, walk 42, cop 61 green; lower-std fixpoint, clippy, pre-push green
Gate: green
Found: `fn rebuilt(pairs: ref Vec[(u32, String)], mut into: Vec[(u32, String)]) { for pair in pairs { let (a, b) = pair; into.push((a, b)) } }` gives NK1343 (rustc mismatched types) on HEAD 60287316, should give NK1102 as `let a = pair.0; let b = pair.1; into.push((a, b))` already does (ADR-282 D2); suspected: the tuple pattern of a `let` over a lent tuple binds `b` as `String`, not a view (check_core_stmt.nika let-pattern binding; settle by `let z: i64 = b` in the loop showing the type)
Needs: none
Issue: I7 suspected cause confirmed: a tuple has no view form (as_a_view leaves Ty::Tuple), so the element stays `(u32, String)` and fits the keeper
Friction: closure syntax in compiler .nika is `fn(x) { .. }`; `|x|` cost one lower-std cycle
Disk freed: 0 (target/nikaia-project-tests 2.2G, / 13G free of 252G, no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-30: auto-accepted (Result/Deviation as written)
