Result: done
Files: crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/an_empty_list_walked_by_for_typed_by_a_lent_element.nika tests/compiler/tests/an_empty_list_walked_by_for_typed_by_a_lent_element.stdout tests/compiler/tests/known/an_empty_list_walked_by_for_typed_by_a_lent_element.nika tests/compiler/tests/known/an_empty_list_walked_by_for_typed_by_a_lent_element.stdout
Commit: An empty list or set walked by `for` is typed by an element lent as a view, kept or handed back (NK1343)
Body: Cause traced (as the issue suspected, `check_core_stmt_spelled_below`): the list's `let` got a type only for a number or a `bool`, so `&x` handed to a `&str`, `&[u8]` or `&[T]` parameter left rustc inferring an unsized element. The issue's probe as written stops at NK1383 today (`s.len()` on text, ADR-320); with `s.bytes.len()` it gave NK1343 "the size for values of type `str` cannot be known at compilation time" and by ADR-135 D2 prints `ok`, as it now does. The text-tier pass declares the `let` as `Vec[T]` from the element's first use that goes into a declared position of this file (`adopt_walked`, text_tiers.nika), so a list filled after the walk, a kept element and a returned one work as with the type written; it covers `[]`, `Vec()`, `collections::HashSet()` and `collections::BTreeSet()`, walked as `p`, `p.iter()` or `p.iter().enumerate()`. Where the callee is another file's or std's, or the list is in a `Shared`, the checker writes the type for text, `Bytes`, `scalar` and lists too, asked before a lent argument leaves `check_arguments`. On the way: a second walk of an empty list of numbers reads its elements out of the view (it was NK1343 mismatched types).
Fixes: #3889
Tests: tests/compiler an_empty_list_walked_by_for_typed_by_a_lent_element failed on $NIKAIA_OLD (NK1343), passes now, moved into tests/ by `nikaia test --known`; filters empty_list, empty, walked, text_tier, either, literal green with --both-settings; `it` list_literal:: text_tiers:: 69 green; pre-push green (expectations 1123); clippy green; lower-std fixpoint reached; cross-file callee checked by hand in a two-file package
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An empty list or set walked by `for` (`let p = []`, `for x in p { show(x) }`) takes its element type from the first use of the element that declares one also where that is text, `Bytes`, a list or a struct, lent, kept or returned, and when the list is filled later (ADR-135 D2). It was an internal compiler error.
Issue: broke I5: the Found's probe calls `s.len()` on text, which is refused with NK1383 (ADR-320), so it never reaches the defect as copied; `s.bytes.len()` does
Friction: `nikaia fmt` of text_tiers.nika and check_core_stmt.nika rewrites parts nobody changed (#4100), so own hunks had to be separated by hand
Disk freed: none; target/nikaia-project-tests 5.8G, / has 18G free; new cache entries over 100 MB: none
Reviewed: 65824eca9cb6d216c39b41ca5d2b6852b81323430942edcbebd1c262298fbe94
Pushed: local 5bdde3a16498d7be2a6e9d2d7f4d5897d81d973b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
