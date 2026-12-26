Result: done
Files: crates/nikaia-std/src/compiler/prover_scope.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/prover_scope.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs tests/compiler/tests/a_bool_or_a_fieldless_enum_part_proves_db_raw.nika tests/compiler/tests/a_bool_or_a_fieldless_enum_part_proves_db_raw.stdout
Commit: A bool or a fieldless enum part of a raw sink is proved: it shows as a few fixed words (ADR-raw-sinks-1 D2)
Body: The prover's new scope set `worded` holds names whose type is bool or a program enum with unit variants only (pub parameters, lets with a written type or an inferred one from the checker's whole_lets, which now records bool and enum lets); raw_sink_part proves a part that is such a name, a bool literal, a `!`, a comparison or `&&`/`||`, or a call of a free function returning such a type. An enum with a payload (`Text(String)`) stays tainted.
Fixes: #2633
Pushed: local 2b3b891a965aa6c4906bb8e59c52e83e1452f301
Tests: new tests/compiler a_bool_or_a_fieldless_enum_part_proves_db_raw --both-settings passes; it failed on the unfixed compiler (NK1308 on `on`, `b`, `name == "y"`, `c`, `!name.is_empty()`, `g`, `flag(name)`, `o`, `pick(name)`, `name == "z"`); --filter raw_sink 14 passed; the_text_of_db_raw_is_a_raw_sink and a_pub_parameter_at_a_raw_sink_is_from_outside --both-settings pass; lower-std fixpoint stable; clippy -p nikaia-std clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A bool or a fieldless enum in a raw sink's text no longer draws NK1308: `db::raw(f"... {name == \"x\"}")`, `{flag(name)}` or `{order:?}` of `enum Order { Asc, Desc }` shows only a few fixed words, so outside input cannot shape the SQL through it (ADR-raw-sinks-1 D2); an enum carrying a String still warns.
Issue: complete
Owner: none
Comment: #2634 #2633 proves bool and fieldless enum parts of a raw sink; a float part (`{f}` from `parse_f64`) still draws NK1308 and is left for this issue.
Friction: none
Disk freed: none (cache 556M kept, 12G free of 252G; no new entry over 100 MB)
Reviewed: 8beb62b6451b137b97e9b325c1f9af5bcd03362e32af93b589ff1fd2e47a8136
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
