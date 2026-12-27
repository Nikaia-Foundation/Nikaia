Result: done
Files: crates/nikaia-std/src/compiler/emit_core_types.nika crates/nikaia-std/src/compiler/lowered/emit_core_types.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_view_of_a_value_with_a_pausing_cleanup_is_a_view_of_its_wrapper.nika tests/compiler/tests/a_view_of_a_value_with_a_pausing_cleanup_is_a_view_of_its_wrapper.stdout
Commit: A `ref` parameter of a type whose cleanup may pause is lowered `&Cleaned<T>`, not `Cleaned<&T>`
Body: Met on the way to #2867: `fn look(r: ref Res) throws { println(f"{r.name}") }` with `Res: Cleanup` (a cleanup that may pause), called `look(Res { name: "a" })` from a non-sync `main`, was NK1343 on develop edf6fa280 ("the trait bound `&Res: nikaia_std::cleanup::Cleanup` is not satisfied", "no field `name` on type `Cleaned<&Res>`"), at a method's `ref Res` parameter alike and for a bound `let r = Res {..}; look(r)`. Traced: emit_core_ty_named (emit_core_types.nika) pushed the reference and then wrapped the whole text, `Cleaned<&Res>`, while every caller lends the wrapper (`&Cleaned::new(Res {..})`). Fix: a view of a cleaned type puts the reference outside the wrapper, `&Cleaned<Res>`, whose `Deref` reaches the fields (ADR-297 D1). The program now prints what it reads and runs the cleanups.
Changelog: A `ref` parameter of a type whose cleanup may pause (`fn look(r: ref Res)`) now builds; it was an internal compiler error (NK1343) from the Rust it lowered to (ADR-297 D1).
Reviewed: 2e8c34e1734e817da754060fe2a89cb2f4608dfc9bb146e805729b52e8aada2e
Pushed: local 80dcaaaa8ffd9560772a1bb7fd4c50b9cc075d8a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
