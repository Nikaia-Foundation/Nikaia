Result: done
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs
Commit: checker: guard the two parts of the wanted array in check_core_args_made_as, so no new index check is unproved
Body: 6be577d42c read into[0] and into[1] of a clone whose length the prover had lost, so check_core_args.nika held 17 unproved index checks against a ledger of 15. The guard asks into.len() beside held.len().
Pushed: local 9f4b631f395639b95a7c0fd9357040b5ad5d850b
Tests: unproved.nika --check green (compiler index 985; overflow fell, ledger not rewritten); tests/compiler list_literal (15), wrong_length_for_its_place, repeated_literal, literal_no_array green; clippy and fmt clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: 0693c7b47ce0523200813881d0f41799f2e95c4fc6cd92ccc241dab3356fe271
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
