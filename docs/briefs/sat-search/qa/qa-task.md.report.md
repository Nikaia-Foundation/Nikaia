Result: done
Files: packages/logic-sound/src/main.nika packages/logic-sound/nikaia.contracts packages/logic-sound/nikaia.derived packages/logic-sound/nikaia.lock
Commit: logic-sound passes its claims the checker's assignment as two bytes per atom
Body: 9344ccf4e6 made `value` of `sv_rule_learn` and `sv_rule_xor_clause` a `Vec[u8]` indexed by literal; the claims and their tests still passed one `i64` per atom. That was NK1102 in `nikaia test` and stopped the ledger refresh.
Pushed: local 399d0f98240c070d9cf9579273ea7cda3475d77d
Tests: nikaia test --project packages/logic-sound (18 passed, on a copy); ledgers.nika --refresh, --check and workgate.nika green on the lane's HEAD (not on a merge with develop)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: a change of a `pub` signature in packages/logic is not caught by `nikaia test --project packages/logic`; packages/logic-sound is its only other caller. check.log also shows NK2202 in std's runtime/stdout.nika during "re-lowering from theirs" (the merge fell back to ours and went on; not a red step, not looked into).
Disk freed: none
Reviewed: b5cf0e4fc2bb8f49b4fb6c35b4f62f12c59c6046dfb9854e85a0a5bfa084f3b4
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
