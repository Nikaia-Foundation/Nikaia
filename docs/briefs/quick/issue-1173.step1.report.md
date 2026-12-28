Result: done
Commit: `x = xs.iter().collect()` builds the set, map or text its place holds
Body: an assignment never asked `collect_by_use`, which a `let`, a field literal and a result ask. A `Vec` place already worked, a field of `self` included; a set, a map, a `String` or a `C[T]?` from `T?` items was NK1105. ADR-collections-v4 D35 names the assigned place.
Part: #1173
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs docs/specification/adr/adr-collections-v4.md tests/compiler/tests/a_collect_assigned_builds_what_the_place_holds.nika tests/compiler/tests/a_collect_assigned_builds_what_the_place_holds.stdout tests/compiler/tests/a_collect_assigned_that_does_not_fit_is_refused.nika tests/compiler/tests/a_collect_assigned_that_does_not_fit_is_refused.stderr 
Tests: nikaia test --both-settings --filter collect --filter _assigned: ok; expectations green (994)
Gate: green
Changelog: `x = xs.iter().collect()` builds what `x` holds. Assigning a `.collect()` to a field, a name, an element or a map slot builds the set, map or text the place holds, as a `let` that declares it does; it was refused with NK1105 (ADR-collections-v4 D35, #1173).
Reviewed: e9cea4ff3b211cd1505d21240050683b3eb25da07a162cb2fc6dae290cba94ec
Pushed: local b52e9236b8b04b8b70d4326372c730d1ef8d1f20
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
