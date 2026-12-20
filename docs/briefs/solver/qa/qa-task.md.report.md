Result: done
Files: tests/compiler/tests/solver_regress.stdout
Commit: tests: re-record solver_regress for the bofill step count the new elimination pivot changes
Body: bofill-scheduling is still proved; its count went 2215 -> 2191 and the presolve figure l1007 -> l1114 after b72583e08, PAR-2 799.7 -> 797.3. Nothing else differs.
Pushed: local 20542be547ee64952e5f7af440a2f16d1337989b
Tests: nikaia test --filter solver_regress passes after bless
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none
Reviewed: fb9a080a9b47c40c778cc547dfd5d0fd2601b509d6b5de05158c201f0b2debc2
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
