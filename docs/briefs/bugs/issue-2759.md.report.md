Result: done
Files: crates/nikaia-std/src/compiler/check_arm_leaves.nika crates/nikaia-std/src/compiler/check_binds.nika crates/nikaia-std/src/compiler/check_core_expr.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_arm_leaves.rs crates/nikaia-std/src/compiler/lowered/check_binds.rs crates/nikaia-std/src/compiler/lowered/check_core_expr.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs tests/compiler/tests/let_over_arms_lends_option.nika tests/compiler/tests/let_over_arms_lends_option.stdout
Commit: A let over arms that hand on a lent option binds it lent, for ref T? parameters
Body: The checker records the reads of names bound lent (CheckFlow.lent_name_reads, set in check_core_expr's Variable arm). A `let` (single name, check_core_stmt_let) or a tuple-let part (tuple_let) of a reference-nullable type whose every value leaf is such a read (leaves_hand_on_lent_names in check_arm_leaves) is now bound `lent`. the_compiler_writes_the_reference then records it in lent_args, and the emitter writes `.as_ref()` as it does for the arm's own name.
Fixes: #2759
Tests: issue probe prints 4; new tests/compiler/tests/let_over_arms_lends_option (tuple let, single let, let r = ret, arm itself, null and else cases) passes --both-settings, failed on unfixed 47abac574 with 3 NK1343 rustc errors (expected Option<&T>, found &Option<T>); --filter nullable 27, lent 146, tuple_let 3 passed; lower-std fixpoint holds; cargo fmt, clippy -D warnings, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: an option bound by a `let` (plain or tuple-destructuring) from `match` arms that hand on a lent arm binding can be passed to a `ref T?` parameter; it compiled to a rustc type error before (#2759).
Issue: wrong I7: the suspected cause is half right. lent_args does lack the node, but this is not specific to tuples: any `let`-bound local was never marked lent, so the single `let ret = match item { Item::F { ret, .. } => ret, ... }; named(ret)` failed the same way
Owner: none
Comment: none
Friction: scripts/probe.nika refuses a probe file in the scratchpad ("not a relative path below the working directory"), so probes ran as `target/fast/nikaia run <abs path>`
Disk freed: 0; target/nikaia-project-tests 1.3G, / 14G free of 252G, no new cache entry over 100 MB
Reviewed: 9525977f7d2f157db28f155312a87a37a998a147a73c71f621c47d60b678b792
Pushed: local 115364b12068c1b86e309e27ca5d161055bec7e4
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
