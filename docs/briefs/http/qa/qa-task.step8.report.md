Result: partial
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_meaning.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_proof.rs packages/logic-sound/src/main.nika packages/logic/src/sv_meaning.nika packages/logic/src/sv_proof.nika scripts/gate.nika tests/compiler/tests/a_site_is_asked_once_for_the_check_and_the_lowering.nika tests/compiler/tests/commit_fixes_and_part.nika tests/compiler/tests/drive_merge_check.nika tools/kani.nika
Commit: warnings: the new ones of the merged batch are fixed, and packages/logic-sound builds its tests
Body: Copies made only to lend are gone, and gate.nika names the compiler it runs for logic-sound with a literal. logic-sound's tests did not compile: they bind a rule's result before asserting it (sort_by_key has no touches line, NK1194), and SvQuery.apps is pub like the other fields they build.
Pushed: local b6af1c3cfa2657cd1f6c5e46c3ee9434792e0033
Tests: logic-sound 18 passed; gate, kani_driver, the three edited programs and lowered_digest_names_its_set passed; clippy green
Gate: red
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Reviewed: 981bc946e42286961e7ba99e9e64cca89a6a96bbf1f697510d70b6faaacd53cd
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhePpfb767QBfML149Y
