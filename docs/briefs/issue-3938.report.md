Result: done
Gate: green
Tests: new tests/compiler/tests/a_struct_of_a_shared_view_is_a_copy.nika --both-settings ok; on the unfixed binary (8bfb43979's build, 2026-12-16) it drew NK2105 "using `a` again, but it was bound to `b`" and the same for `c`; tests/compiler --filter copy 42 passed, --filter view 397 passed, --filter a_small_copys_self 1 passed; nikaia test --std --filter grammar_ 21 passed; lower-std fixpoint reached; cargo fmt clean; cargo clippy --all-targets -D warnings clean
Deviation: text is not a copy part: a `String`/`str` view counts as no copy, since the tier passes lower a plain `String` field as `&str` (`struct D { s: String }` became a copy and a_view_that_does_not_copy_is_not_copied, ADR-387 D2, and five text-field tests failed) and NK1261 says a field's `ref String` says what `String` says (ADR-text-representation-v2 D2)
Deviation: To build 2 (a `ref mut` field stays no copy) has no test program: `struct Sink { all: ref mut Vec[i64] }` draws NK1158 outside `extern "C"`; `a_copied_part` answers false for a mutable `Ty::Pointed`
Deviation: `lent_by_value` (#3939) now also refuses a result that holds a view anywhere (`copy_holds_a_view`), since a result type that copies may now be a struct of views, which could view a by-value self
Found: none
Changelog: A struct of shared views is a copy | A struct or enum whose parts are numbers, copies or shared views (`ref Array[T]`, `ref T` of a non-text type) is a copy, as ADR-294 D9.1 says: it stays usable after `let b = a` or a call that takes it, and lowers with `#[derive(Copy)]` (std's `AsciiClass`, and the compiler's own view-holding contexts such as `Asked` and `BufferAsk`); text, however lowered, and `ref mut` stay no copy
Issue: ok by I1-I13; the suspected cause (`a_copied_part` refuses a view part) held
Files: crates/nikaia-compiler/src/check_copies.nika crates/nikaia-compiler/src/check_types.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/lowered/check_compare.rs crates/nikaia-compiler/src/lowered/check_copies.rs crates/nikaia-compiler/src/lowered/check_types.rs crates/nikaia-compiler/src/lowered/emit_state.rs crates/nikaia-compiler/src/lowered/fold_bound.rs crates/nikaia-compiler/src/lowered/json/lowered.rs crates/nikaia-compiler/src/lowered/json/lowered/main.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/lowered/maps.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered/threads.rs crates/nikaia-compiler/src/lowered/view_changes.rs crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/grammar_ascii.rs tests/compiler/tests/a_struct_of_a_shared_view_is_a_copy.nika tests/compiler/tests/a_struct_of_a_shared_view_is_a_copy.stdout
Commit: A struct of shared views is a copy
Fixes: #3938
Reviewed: 371acc9a8123422072a1abd529c21d99c1268e407b64e46872d265d0238fb890
Pushed: local d64ece46327c7ef0c282f96f442bdb194ce6cf7c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
