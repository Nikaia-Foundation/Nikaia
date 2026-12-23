Result: partial
Files: scripts/gate.nika tests/compiler/tests/a_site_is_asked_once_for_the_check_and_the_lowering.nika tests/compiler/tests/commit_fixes_and_part.nika tests/compiler/tests/drive_merge_check.nika tools/kani.nika
Commit: warnings: the new NK1350 and NK1308 sites of batch E in scripts, tools and tests are fixed
Body: Copies only lent are dropped. gate.nika names the built compiler by its literal path for the logic-sound run (NK1308). The four failing Rust tests and the other warnings are fixed by the merge of origin/red/next, committed before this one.
Tests: it proofs_file:: prove:: type_rules:: typecheck:: range_spelling:: 168 passed; tests/compiler drive_merge_check, commit_fixes_and_part, a_site_is_asked_once.., gate_full_dry_run, kani_driver_* (2), perfgate_baseline, perfgate_trust, solver_targets, workgate_baseline passed; pre-push expectations (1024) and area-tests green, derived fixed afterwards, walk-version red (see Deviation); clippy and fmt green
Gate: red
Deviation: pre-push walk-version is red on the merge: red/next's dc3990d2b6 edits bounds_matched.nika, bounds_walk.nika, prover_state.nika (copies and `ref`s only, no verdict changes) and WALK_VERSION was not raised; left as red/next has it
Found: none
Needs: supervisor decision: the warnings step stays red on packages/logic-sound only (64 NK1300 above the census: lg_sound.nika 21, main.nika 43). ADR-270 D30 keeps these claims unproved at `unproved-claims = "warn"` on purpose, and #4361 says a new warning is never added to the census; either warnings.nika leaves this package's NK1300 out, or the census takes them, or batch E lands without the package
Changelog: none
Issue: complete
Owner: none
Friction: the merged batch's warnings step was red on origin/red/next too, so every lane that rebases onto red/next meets the logic-sound warnings
Disk freed: none
Reviewed: dac2b225244e3b82c20caa96d3b652d1f359d1ca0dbb69eadbc81b5cc1f088f2
Pushed: local 40b6e5a14347e99d7a93e989364b5b094e8ca5c7
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
