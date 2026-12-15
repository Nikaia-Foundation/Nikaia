Result: done
Gate: green
Tests: comptime_text_from_a_call_read_in_a_loop 1 passed --both-settings (both shapes, `let counted = NAME` and `names.insert(NAME)` in a loop, drew NK2105 on the unfixed binary); constant_call_in_a_loop 2 passed; comptime 31 passed; clippy and cargo fmt clean; lower-std fixpoint holds
Deviation: To build 2 uses an inferred `collections::BTreeSet()`: with a written `BTreeSet[String]` a literal comptime is refused too (NK1102, a view where an owned String is wanted), so "as a literal comptime does today" holds only for the inferred set; To build 3 left out: the hoisted `let counted` in bounds_matched.nika reads as well as an item-level comptime and a change to a bounds_*.nika re-proves std
Found:
Needs:
Changelog: A `comptime` text computed by a call crosses to run time as a view, as a literal one does (Part II 10.2): reading it inside a loop, or keeping it in a set, no longer draws NK2105. The compiler's own `COMPTIME_BLOCK_TYPES` now lowers as a view.
Issue: fits I1-I13; the suspected cause (hands_over_path_of) was wrong I7: the cause was check_core_comptime_arrives, which turned only `String?` into a view and left a call's owned `String` as owned
Friction:
Files: crates/nikaia-compiler/src/check_core_comptime.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_comptime.rs crates/nikaia-compiler/src/lowered/comptime_tree.rs tests/compiler/tests/comptime_text_from_a_call_read_in_a_loop.nika tests/compiler/tests/comptime_text_from_a_call_read_in_a_loop.stdout
Commit: Read a comptime text computed by a call as a view, so a loop may read it
Fixes: #3922
Reviewed: ac73baca0633a1fb39fd5349025cce780e0203e28010f1b2cf4df64d3f4ed52b
Pushed: local 045e5335c0345c0558cdbd186aa906cd2dc9a1d8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
