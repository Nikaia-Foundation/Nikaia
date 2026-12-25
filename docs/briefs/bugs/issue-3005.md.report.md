Result: done
Files: crates/nikaia-std/src/compiler/check_buildtime.nika crates/nikaia-std/src/compiler/check_core_expr.nika crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_buildtime.rs crates/nikaia-std/src/compiler/lowered/check_core_expr.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs tests/compiler/tests/an_empty_list_read_only_for_its_length_is_refused.nika tests/compiler/tests/an_empty_list_read_only_for_its_length_is_refused.stderr tests/compiler/tests/an_empty_list_typed_after_its_length_is_read.nika tests/compiler/tests/an_empty_list_typed_after_its_length_is_read.stdout crates/nikaia-std/src/compiler/nikaia.proofs
Commit: An empty list read only for its length, or a tuple's empty-list part, is NK1153, not rustc's NK1343
Body: Cause traced: check_core_expr_variable (check_core_expr.nika) cleared the NK1153 mark on any read of the name, `p.len()` included, and check_core_stmt_let registered only a bare `[]`, not one inside a tuple. Now check_core_method_an_empty_map_read (check_core_method.nika) keeps the mark for `len`, `is_empty` and `clear` on an empty list as it already did for an untyped map (ADR-285 D43); the `let` registers a tuple's first empty-list part as `p.N` (check_core_stmt_an_empty_part); a read of another part (`p.1`) puts the mark back (check_core_expr_another_part); NK1153's help names the tuple's `let` for a part (check_buildtime.nika). Probe `fn main() throws {\n    let p = []\n    println(f"{p.len()}")\n}` gave NK1343 "type annotations needed for `List<_>`", now NK1153 "`p` is an empty list, and nothing says what it holds." (ADR-135 D2); `let p = ([], 1)` with `p.0.len()` now NK1153 "`p.0` is an empty list".
Fixes: #3005
Tests: new an_empty_list_read_only_for_its_length_is_refused (stderr, four NK1153 refusals; fails on $NIKAIA_OLD with NK1343) and an_empty_list_typed_after_its_length_is_read (stdout, len before push still accepted), both --both-settings green; the 13 empty-list program tests green; it list_literal:: map_reads:: numbers_by_use:: handed_over:: indexing:: green (74); lower-std fixpoint (the second run wrote nothing); clippy, fmt, pre-push green
Gate: green
Deviation: none
Found: a destructured empty list still reaches rustc (ADR-135 D2 says refuse it as NK1153): `fn main() throws {\n    let (a, b) = ([], 1)\n    println(f"{a.len()} {b}")\n}` gives NK1343 "type annotations needed for `(List<_>, i32)`" on target/fast/nikaia built from 90f9f6419 plus the fix for #3005; expected NK1153 naming `a`; suspected: check_core_stmt_let (check_core_stmt.nika) registers empty lists in flow.empty_lists only when `names.len() == 1 && shape.len() == 0`, so a tuple pattern is never asked (check: the same registration for each pattern name)
Found: an empty list walked by `for` and typed by nothing still reaches rustc (ADR-135 D2 says refuse it as NK1153): `fn main() throws {\n    let p = []\n    for x in p {\n        println(f"{x}")\n    }\n}` gives NK1343 "type annotations needed for `List<_>`" on target/fast/nikaia built from 90f9f6419 plus the fix for #3005; expected NK1153 naming `p`; suspected: check_core_expr_variable (check_core_expr.nika) clears the mark on the `for`'s read of `p`, and nothing asks whether the element's uses type it (check: keep the mark across a `for` whose element is only printed)
Needs: none
Changelog: An empty list used only by `len`, `is_empty` or `clear`, or an empty list inside a tuple, is now refused as NK1153 (ADR-135 D2) instead of reaching rustc as an internal error.
Issue: complete
Owner: none
Comment: none
Friction: `nikaia test --bless` writes no new `.stderr`; the empty file has to exist first
Disk freed: none (target/nikaia-project-tests 2.4G, / 5.3G free, no new cache entry over 100 MB)
Reviewed: 51bf798208fc58c524b28978095b1d0261acf130dfd6bbc66522353587520229
Pushed: local 5a9106c7cc65d161b3c31860054d63ee7850e5f9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
