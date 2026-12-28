Result: done
Files: crates/nikaia-compiler/src/ty.nika crates/nikaia-compiler/src/check_buildtime.nika crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-compiler/src/lowered/check_buildtime.rs crates/nikaia-compiler/src/lowered/check_core_args.rs tests/compiler/tests/a_list_that_mixes_a_view_and_a_value_says_which_is_the_view.nika tests/compiler/tests/a_list_that_mixes_a_view_and_a_value_says_which_is_the_view.stderr tests/compiler/tests/known/a_list_that_mixes_a_view_and_a_value_says_which_is_the_view.nika tests/compiler/tests/known/a_list_that_mixes_a_view_and_a_value_says_which_is_the_view.stderr
Commit: NK1154 says which of two elements written alike is the view
Body: `[v, S { t: [1] }]` with `v` a view said "mixes `S` and `S`" and says "a view of an `S` and an `S` of its own" now (ADR-views-v5 D4), also for a list in a list and a tuple. Traced: check_core_list_literal handed a_list_whose_elements_disagree the first type as `shown()` text, which leaves the view out; it hands over the type now, said by `spoken` against the other. Where the two are written differently the first is said as before. Two tuples written alike with views at different places read "whose parts are views" on both sides in every message (NK1103 too); `spoken` (ty.nika) names the places now, "whose first part is a view".
Fixes: #5110
Tests: a_list_that_mixes_a_view_and_a_value_says_which_is_the_view failed on the unfixed compiler (its known defect, committed before) and was moved into tests/ by `nikaia test --known`. Green: `tests/compiler` at both settings, filters mixes, tuple, in_a_list, views; `it` list_literal, integer_widening, float_literals, units (70); clippy; fmt; lower-std fixpoint; unproved; pre-push (expectations 1296)
Gate: green
Deviation: none
Found: two types whose views stand at different places of a tuple inside a list read alike in a message: `struct S { t: Vec[i64] }` / `fn a(all: ref Vec[S]) -> i64 {` / `	let v = all.get(0) ?? return 0` / `	return [[(v, S { t: [1] })], [(S { t: [1] }, v)]].len()` / `}` / `fn main() throws {` / `	println(a([S { t: [1] }]))` / `}` with `nikaia run` gives "This list mixes a `Vec[(S, S)]` whose items are views and a `Vec[(S, S)]` whose items are views", expected the two told apart, as two such tuples outside a list are ("whose first part is a view"; ADR-views-v5 D4); traced: `spoken` (ty.nika) asks places_said_as_views only for a tuple that is the whole type, and says any other type by viewed_parts, one level deep.
Needs: none
Changelog: NK1154 says which element is the view | A list literal that mixes a view and a value of one type said "This list mixes `S` and `S`"; it says "a view of an `S` and an `S` of its own" now. Two tuples that hold views at different places are told apart by the place, "whose first part is a view", in every message that compares them.
Issue: complete
Friction: none
Disk freed: none; target/nikaia-project-tests 2.5G, / 12G free, new entry over 100 MB: rlib/4f5e82b28037 395 MB
Reviewed: 992eb1c96fcd0c4d594f14e6cf3a2087e3a846ac5dcf3cb7d1f5cca84681a0a6
Pushed: local 286b41e73cbe7041b5e1d186e16e2770171f2aca
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
