Result: done
Files: crates/nikaia-compiler/src/ty.nika crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-compiler/src/lowered.rs
Commit: A ledger's method index splits each key at one character, so check.gate is back under the perf gate's limit
Body: the short checks' three red steps were a full disk (ENOSPC). Behind them, warnings were red (fixed by merging origin/red/batchE, commit "Merge red/batchE into the performance lane") and check.gate was +2.03 % per token over its 2 % limit: method_index and method_keys built a `::` string searcher per ledger key; rsplit(':') finds the same last segment. check.gate 1076.4 M -> 1073.4 M Ir, +1.75 %; baseline unchanged.
Pushed: local d9790e12d59ab9fa873ca7d86f792edd0c011e84
Tests: ledgers --check green; perfgate brc.nikaia,check.gate,check.chain green (check.gate 1073420700, +1.75 % per token); unproved --check current; tests/compiler filters a_batched_test_program_keeps, warnings_census, a_binding_carries, method: 141 passed; warnings on ty.nika green; the full changed-test set left to the driver
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the disk filled during the short checks and the step list named build failures; freed /tmp/qa-perf and incremental caches (6 GB); check.gate has 0.25 % margin left and its token count moved with the frozen input's conversion after the baseline row was recorded
Disk freed: 6 GB (/tmp/qa-perf, incremental caches, target/nikaia-example-tests); 8.5 GB free at the end
Reviewed: 4c7cefddfe1657ff9d6f9faec6acc44d3d894a62b0d4824bbb65568cd94a57ec
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
