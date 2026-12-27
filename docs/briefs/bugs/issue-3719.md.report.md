Result: done
Files: crates/nikaia-compiler/src/check_core_comptime.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_comptime.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/tests/it/build_time.rs tests/compiler/tests/known/a_comptime_run_or_table_of_text_is_a_view_without_ref.nika tests/compiler/tests/known/a_comptime_run_or_table_of_text_is_a_view_without_ref.stdout tests/specification/COMPILES.txt tests/specification/EXPECTED.txt tests/compiler/tests/a_comptime_run_or_table_of_text_is_a_view_without_ref.nika tests/compiler/tests/a_comptime_run_or_table_of_text_is_a_view_without_ref.stdout
Commit: checker: a comptime String, Array[T] or Fixed of text is a view without ref
Body: check_core_comptime_binding now reads the declared type through check_core_comptime_viewed (String -> text view, Array[T] -> ref run, inside Array[T, N], Fixed and tuples; T? left to check_core_comptime_arrives #1087); the NK1166 "no length" refusal of ADR-311 D3 is gone (superseded by ADR-views-v5 D11), with its Rust test in build_time.rs and the spec example 20-nikaia-advance.md #4 now compiling (COMPILES/EXPECTED).
Fixes: #3719
Tests: known test failed on c2973b659 (NK1166/NK1170), passes now and moved out of known/; nikaia test --both-settings --filter comptime 38/38; it build_time:: fixed_map:: slices:: specification:: 68/68; clippy, fmt, pre-push green
Gate: green
Deviation: the struct-field case of the issue's probe (BAG.label) is not fixed: it needs a decision, filed under Found
Found: `struct Bag { label: String, n: i64 }` `comptime BAG: Bag = Bag { label: "a", n: 1 }` `fn main() throws { println(BAG.label) }` (nikaia run main.nika, HEAD build) gives NK1167 "`BAG.label` is a `String`, which a `comptime` can't hold"; ADR-views-v5 D15/D5 suggest a String field fixed by the build is a text view, but the checker cannot know the text tiers' per-field choice; suspected check_boundary.nika unwritable_field / check_consts.nika unwritable_in; no decision yet
Found: `comptime MAYBE: ref Array[i64]? = [6]` `fn main() throws { println(f"{MAYBE?.len() ?? 0}") }` (nikaia run, HEAD build) gives NK1127 "`MAYBE` can't be computed while the program is built", should print 1 as `comptime M: ref Array[i64] = [6]` does (ADR-views-v5 D11, ADR-311 Option crossing #1087); cause unknown, suspected check_core_comptime_arrives handling only a nullable String
Needs: none
Changelog: A `comptime` declared `String`, `Array[T]`, `Fixed[String, V]` or a tuple of them is a view of what the build fixed, with no `ref` written (ADR-views-v5 D11, D15); NK1166 for an `Array[T]` with no length is gone.
Issue: met I1-I13; I7 cause was unmarked: it is check_core_comptime_binding checking the declared type as written instead of as its view
Owner: none
Friction: none
Disk freed: none; cache 925M, 41G free, no new entry over 100 MB
Reviewed: 128020700ad85c93dca61f04d94ce778b9e016cc7b764f0642ce772754666c3a
Pushed: local 5b2701b4026b1b22183dea53b07fa36b141fc784
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
