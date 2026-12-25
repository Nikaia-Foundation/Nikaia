Result: partial
Files: benches/brc/brc.nika benches/hello/bench.nika benches/overlap/lowered.nika benches/par-map/par_map.nika benches/wide-ops/bench.nika benches/yaml/bench.nika crates/nikaia/tests/fixtures/measurements.nika crates/nikaia/tests/fixtures/sql_statement.nika scripts/drive.nika scripts/gate.nika tests/build-time/nikaia.contracts tests/build-time/nikaia.derived tests/build-time/nikaia.lock tests/build-time/src/option_defaults.nika tests/language/nikaia.contracts tests/language/nikaia.derived tests/language/nikaia.lock tests/language/src/defects_found_running.nika tests/language/src/handed_over.nika tests/language/src/joining.nika tests/language/src/nullable.nika tests/language/src/sync_of_a_lambda.nika 
Commit: The scripts, benches, fixtures and library tests hold no warning but NK1308
Body: `nikaia fix` for NK1261 and NK1350; NK1111, NK1354, NK1395 and NK2126 by hand (`select` in tests/language is `async(race)`); ledgers refreshed.
Part: #4360
Pushed: local 3bf191f08c928ebddf885fe46ba05b499b58d160
Tests: tests/language 404, tests/build-time 41, 269 programs of tests/compiler (drive_, gate_, grammar_, process_, http, sink and the language book) all green; it grammar_lowering and dsl_parameters
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Reviewed: e7000a0b6c6adac8cbbffcd5e179bcc448bca4f317fbdce5dfe5dba4e0629db1
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
