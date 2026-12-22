Result: done
Files: crates/nikaia-std/src/compiler/check_core_pilot.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_core_places.nika crates/nikaia-std/src/compiler/emit_expr.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_pilot.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_core_places.rs crates/nikaia-std/src/compiler/lowered/emit_expr.rs crates/nikaia-std/src/lib.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/std.contracts crates/nikaia-std/src/runtime/lowered/meta.rs crates/nikaia-std/src/runtime/meta.nika tests/compiler/tests/reflect_access_value.nika tests/compiler/tests/reflect_access_value.stdout
Commit: meta::Access as a run-time value: let a = P::access (ADR-330 D8)
Body: std::meta::Access is a declared enum in crates/nikaia-std/src/runtime/meta.nika, re-exported in lib.rs as nikaia_std::meta (and through the prelude), with a [type."meta::Access"] entry in std.contracts. check_reflect_path and check_reflect_field_type now type T::access and field.ty::access as meta::Access (new fact reflected_accesses); emit_expr and emit_core_field write nikaia_std::meta::Access::<case> for each copy. A comparison of two accesses is still decided at build time, as before. A user method called access (P::access()) still wins. The issue's probe now prints true.
Fixes: #2305
Tests: new tests/compiler/tests/reflect_access_value (it failed on the unfixed binary with NK1171, 3 type errors; it passes now under --both-settings); reflect_access passes too; it contracts:: 59 passed; clippy and pre-push green; the second lower-std changed nothing (fixpoint)
Gate: green
Deviation: none
Found: a std enum in an f-string hole gets past the checker and reaches rustc: `fn main() throws { let a = par::Order::Kept\n println(f"{a}") }` gives NK1343 "`nikaia_std::par::Order` doesn't implement `std::fmt::Display`". It should be refused with NK1201, as a user enum is (`enum E { A, Bc }` then `f"{E::Bc}"` gives NK1201 "has no text form"). The same happens with meta::Access. Traced to check_exprs.nika a_value_with_no_text_in_a_hole, which skips every name with "::" that no package declares ("A std type ... is left alone"). The fix needs to know which std types have a text form, a contract column, so it is not built here; no decision yet.
Needs: none
Changelog: meta::Access reaches the running program: `let a = P::access` and `field.ty::access` are std::meta::Access values that can be compared, matched, kept and printed with {a:?} (ADR-330 D8).
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 2.0G, 6.4G free, no new entries over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 0ce02947f8d8e37ef1867bcdb7dea89fe70da62990583cf41e1c19405a725611
Pushed: local 9b5e8b7011e850663edd18c82e18bb3e03795557
