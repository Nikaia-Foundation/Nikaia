Result: done
Files: crates/nikaia-compiler/src/emit_grammar.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_grammar.rs crates/nikaia-compiler/src/lowered/toml.rs packages/toml/tests/a_declared_struct.stdout tests/compiler/tests/registry_index_refuses_each_malformed_file.stdout tests/compiler/tests/known/grammar_members_a_wrong_value_names_what_fits.nika tests/compiler/tests/known/grammar_members_a_wrong_value_names_what_fits.stdout tests/compiler/tests/grammar_members_a_wrong_value_names_what_fits.nika tests/compiler/tests/grammar_members_a_wrong_value_names_what_fits.stdout
Commit: grammars: a value of the wrong type in a members rule is refused with what the document could hold there
Body: The rule written for `members[S]` picks a field's alternative by its index with `if(i == N)`, and a failed `if` names its condition as expected, so every message listed `i == 1`. It is now written `not(if(i != N))`: what fails inside a `not` is no expectation. The rule is only called behind the cut after the key, so its error is never recorded by a repetition, which would drop an error marked by a `not`. The known defect (91711cdc00) passes and moved into tests/. A grammar with `null:` still lists its null rule for a field that takes no null, as before.
Fixes: #5379
Pushed: local ed8302d6ae1f253e3c727fbb6c26e3f74894e0c6
Tests: known test fails on a build of the unfixed HEAD, passes now; tests/compiler --filter grammar_ (170, both settings), registry_index (3), packages/toml (3), packages/logic (206); clippy, fmt, pre-push green; lower-std at its fixpoint; reading 2000 TOML tables with a release build costs 46,597,374 instructions before and after (callgrind, binaries differ)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A document value of the wrong type is refused naming only what could stand there, not the compiler's own field guards (`i == 1`).
Issue: complete
Friction: target/fast/nikaia and $NIKAIA_OLD (target/bins/9d6941ec2937) were built before the 18:15 merge that changed 52 files under crates/, although the path carries HEAD's hash; every tests/compiler program failed with NK1343 on function_field_beside (#4963, fixed in HEAD) until I rebuilt HEAD (6 minutes)
Disk freed: none (target/nikaia-project-tests 2.1G, 41G free)
Reviewed: f81afec856b1ecc47101c2e48f704dbd01fecd417111cc05b3db49680d08a7a5
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
