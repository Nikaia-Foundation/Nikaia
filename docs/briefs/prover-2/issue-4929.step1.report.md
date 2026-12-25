Result: done
Files: crates/nikaia-compiler/src/maps.nika crates/nikaia-compiler/src/lowered/maps.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs tests/compiler/tests/a_struct_of_maps_put_into_a_list_field_takes_its_hashers.nika tests/compiler/tests/a_struct_of_maps_put_into_a_list_field_takes_its_hashers.stdout
Commit: A struct of maps put into a list field takes the hashers of the list's elements (#4929)
Body: `pub fn f(mut walk: Walk, one: Round) { walk.rounds.insert(0, one) }`, where `Round` holds hash maps, gave `one` seed parameters of its own and ended in NK1343 (rustc: mismatched types). `MpBody.part_put_in` joins the value's map positions to the list's for push, insert, extend, append, push_back and push_front, unless a declared method has that name; and a body the analysis does not read to its end keeps the joins it did read, beside the grouping by written type. #4929's walk needs it. The two ledgers lose entries no question asks any more.
Part: #4929
Tests: the new program fails on the unfixed compiler with NK1343 and passes in both settings
Gate: green
Changelog: A struct that holds maps can be put into a list field | A `pub` function that pushed or inserted such a struct into a list of its parameter ended in an internal compiler error (NK1343); it now builds.
Reviewed: 01137c6f2dafe823a40bc58c027c86d04f843ac0320634531bba99e154534dea
Pushed: local 75c9cabd24a8313458c7dc8b15f832ccdadd989a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfjX7jVQscs2HX8FFK
