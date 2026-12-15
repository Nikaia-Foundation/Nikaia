Result: partial; steps 1-8 built except `T::access` as a run-time value (`let a = P::access`), which waits for the decision below
Files: 88744d5d (ast/parser field doc, check_facts, check_collect, check_core_places, check_core_pilot, check_core_expr, check_buildtime, emit_core_places, emit_expr, node_numbers, lowered, tests reflect_doc + type_kind_named_gone); 373b995b (check_core_pilot, check_function, emit_misc, lowered, test reflect_access)
Commit: A type and a reflected field answer their /// lines; meta::Type::Named is NK1171 (ADR-329 D2, ADR-330 D7) / T::access and field.ty::access compare with meta::Access::X, decided per copy (ADR-330 D8)
Body: step 5 (NK1231) already held for let, argument, println, list and field.ty::kind, so no change; Rust added (allowed under #1214, grammar block): the parser's `field_def` rule takes `doc:doc_here`, and variant fields get `doc: None`; a generic that asks only `T::access` or `T::doc` is now copied per type (check_function_reflects_on), so it reads the copy's type, not the generic one
Fixes: none
Pushed: local 373b995b
Tests: new tests reflect_doc, type_kind_named_gone and reflect_access fail on the old binary (NK1180, no NK1171, NK1180) and pass --both-settings; neighbours green --both-settings: type_kind 3, reflect 6, match_on_a_kind 3, type_arguments 4, reflected_field_ty, grammar_a_match_on_a_kind, a_function_takes_a_reflected, kept 81; it doc_comments/parse_error/parser 21 passed; fmt, clippy -D warnings and pre-push green
Gate: green
Deviation: none
Found: `struct P { x: i64 }` then `fn main() throws { let a = P::access; println(f"{a == meta::Access::Owned}") }` gives NK1171 "`P` has nothing called `access` to reach with `::`"; `P::access == meta::Access::Owned` (built) is true; no decision yet: ADR-330 D8 declares `pub enum Access { Owned, Shared, SharedMut }` but does not say whether it reaches run time (D6 keeps only `meta::Type` at build time) or which std module holds it (no `meta` module exists in crates/nikaia-std/src); suspected place to build it: check_core_pilot.nika check_reflect_path, emit_misc.nika kind_named
Needs: supervisor decision: is `meta::Access` a run-time enum of std (and where does it live), or only for build-time comparison and `match T::access`?
Changelog: A struct, an enum and a reflected field answer their `///` lines as `T::doc`, `field.doc` and `field.ty::doc` (ADR-329 D2, ADR-330 D2); `meta::Type::Named` is NK1171 (ADR-330 D7); `T::access == meta::Access::Shared` and `field.ty::access` say how a type is reached, decided for each copy while building (ADR-330 D8)
Issue: broke I3: no *Done when* section; wrong I13: the 0.0.1317 status says step 3 is done, but `T::doc` and `T::access` were not built
Owner: none
Comment: #859 Status: steps 6 (`.doc`, `T::doc`) and 7 (`Named` is NK1171) built in 88744d5d; `T::access` comparisons built in 373b995b; step 5 already held. Still open: `T::access` as a value, which waits on a decision about run-time `meta::Access`
Friction: `nikaia test --bless` writes no `.stderr` for a refused program, so it was made with `nikaia check tests/X.nika 2> tests/X.stderr`; `nikaia lower tests/X.nika` leaves nikaia.contracts and nikaia.derived in tests/compiler/tests/
Disk freed: target/nikaia-project-tests 2.0G (at limit), / 8.0G free of 252G; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-19: accepted; the rest (`T::access` as a run-time value) is decided in ADR-330 D8 and filed as #2305, queued in this lane.
