Result: done
Files: crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/emit_seeds.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/maps.nika crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_seeds.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/maps.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/ledger_columns.nika crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/ledger_columns.rs tests/compiler/tests/a_made_struct_of_maps_takes_the_hashers_of_what_it_joins.nika tests/compiler/tests/a_made_struct_of_maps_takes_the_hashers_of_what_it_joins.stdout
Commit: A struct of maps made and then put into a parameter's list takes the parameter's hashers (#4929)
Body: A function that makes a struct holding maps and pushes it into the list of a parameter was lowered with the package's hashers for the new struct and the parameter's for the list, which rustc refused (NK1343). `maps.nika` now records which argument groups a function joins, and the seeds of the made struct are the parameter's. It blocked the list of refuting values that #4929 needs.
Part: #4929
Tests: the new program passes; the filters seed 12, hasher 7, map 182 pass
Gate: green
Changelog: A struct of maps can be made and put into a parameter's list | A function that made a struct holding maps and pushed it into a list of a parameter ended in an internal compiler error (NK1343); the new struct now takes the parameter's hashers.
Pushed: local 35d3ce802fd86d91defd17ef7583518faef68cca
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfjX7jVQscs2HX8FFK
