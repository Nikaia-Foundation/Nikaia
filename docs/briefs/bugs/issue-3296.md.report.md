Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_core_leaves.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_core_leaves.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/an_empty_list_walked_by_for_is_refused.nika tests/compiler/tests/an_empty_list_walked_by_for_is_refused.stderr tests/compiler/tests/an_empty_list_walked_by_for_typed_by_its_use.nika tests/compiler/tests/an_empty_list_walked_by_for_typed_by_its_use.stdout
Commit: Refuse an empty list a for walks and nothing types as NK1153
Body: Probe `fn main() throws {\n    let p = []\n    for x in p {\n        println(f"{x}")\n    }\n}` gave NK1343 "type annotations needed for `List<_>`" on HEAD 350f905f6, now NK1153 "`p` is an empty list, and nothing says what it holds." (ADR-135 D2). Cause traced (the issue's suspicion held): check_core_expr_variable (check_core_expr.nika) cleared the mark on the `for`'s read of `p`. Fix: check_core_stmt_an_empty_list_walked (check_core_stmt.nika) keeps the mark across the walk of `p` or `p.iter()` and gives it to every name the head binds, so the element's first typing use clears it (`total += x` still runs); check_core_holes_an_empty_element (check_core_leaves.nika) puts the mark back after an f-string hole that is such an element, since printing types nothing. Covered: `for x`, `for _`, an unread element, `for (a, b)`, `.iter()`, `{x:?}`.
Fixes: #3296
Tests: an_empty_list_walked_by_for_is_refused (NK1343 x5 on $NIKAIA_OLD, NK1153 x5 now) and an_empty_list_walked_by_for_typed_by_its_use (0/1, passes both) green --both-settings; `--filter empty` 19 ok, `--filter for_` 84 ok; lower-std fixpoint stable; clippy -p nikaia-std --features compiler clean
Gate: green
Deviation: none
Found: an empty list walked by `for` whose element a typed `let` takes still reaches rustc: `fn main() throws {\n    let p = []\n    for x in p {\n        let y: i64 = x\n        println(f"{y}")\n    }\n}` gives NK1343 "type annotations needed for `List<_>`" on target/fast/nikaia built from 350f905f6 plus the fix for #3296; expected it to run (the `let`'s type says what `p` holds, ADR-135 D2) or NK1153; cause unknown, suspected the checker types `x` from the `let` but never writes `p`'s element type for the emitter (check: `nikaia lower` the probe and read whether `p`'s `let` carries `Vec<i64>`)
Needs: none
Changelog: An empty list walked by `for` whose element nothing types (unread, `_`, or only printed) is now refused as NK1153 (ADR-135 D2) instead of reaching rustc as an internal error.
Issue: complete
Owner: none
Comment: none
Friction: `nikaia test --bless` writes no `.stderr` for a new failing test until an empty one exists (touched it first)
Disk freed: none (cache 1.2G, 7.1G free; no new entry over 100 MB)
Reviewed: 1e9a20d331cccc82099e1a63b868f566f850bba8f9b9906750995f461af587a4
Pushed: local f86a3a1d6d5ad3ac7ff47924d7287899dbfb535c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
