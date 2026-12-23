Result: done
Files: crates/nikaia-compiler/src/emit_contracts.nika crates/nikaia-compiler/src/emit_core_match.nika crates/nikaia-compiler/src/emit_core_places.nika crates/nikaia-compiler/src/emit_item.nika crates/nikaia-compiler/src/emit_misc.nika crates/nikaia-compiler/src/emit_state.nika crates/nikaia-compiler/src/emit_tables.nika crates/nikaia-compiler/src/emit_types.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_contracts.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/lowered/emit_core_places.rs crates/nikaia-compiler/src/lowered/emit_item.rs crates/nikaia-compiler/src/lowered/emit_misc.rs crates/nikaia-compiler/src/lowered/emit_state.rs crates/nikaia-compiler/src/lowered/emit_tables.rs crates/nikaia-compiler/src/lowered/emit_types.rs tests/compiler/tests/known/a_type_parameter_no_field_names_is_held.nika tests/compiler/tests/known/a_type_parameter_no_field_names_is_held.stdout tests/compiler/tests/a_type_parameter_no_field_names_is_held.nika tests/compiler/tests/a_type_parameter_no_field_names_is_held.stdout
Commit: A struct's type parameter no field names is held by a hidden PhantomData field
Body: emit_tables_phantoms finds each struct parameter no field type names (units and beside); emit_item writes a hidden __nikaia_phantomN: PhantomData<fn() -> K> field; struct literals, all-defaults places, attribute_in_rust and with fill it with PhantomData (with keeps ..base so K stays fixed); Named patterns over such a struct are opened with ..; the known test moves out of known/.
Fixes: #3723
Pushed: local e953ecf0e7969738ce8f74cac1d17f0c851344f7
Tests: issue probe prints 1 (NK1343 before); a_type_parameter_no_field_names_is_held failed on the unfixed compiler, passes both settings; --both-settings filters generic 38, pattern 26 passed; with_ 169 passed, 1 failed: a_function_with_two_references_throws_a_struct_of_static_text, which fails on the old binary too (red on develop); clippy clean, fixpoint empty
Gate: green
Deviation: the enum half of the decision is not built: an enum takes no type parameters (enum E[K] is a parse error), so no enum can leave one unused
Found: none
Needs: none
Changelog: A generic struct with a type parameter no field uses compiles | The emitted struct holds each such parameter in a hidden PhantomData field that literals, with and patterns never name (#3723).
Issue: complete; its enum clause is moot as Nikaia has no generic enums
Owner: none
Comment: none
Friction: none
Disk freed: none; cache 2.0G, disk 16G free of 252G, no new cache entry over 100 MB
Reviewed: 95c78ef3074a878064c9523c36e3ddf1311c1280d87eb79365a14fd1f09fd81d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
