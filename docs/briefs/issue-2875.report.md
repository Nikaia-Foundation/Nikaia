Result: done
Gate: green
Tests: widened tests/compiler/tests/a_clone_through_an_optional_reference_is_a_value.nika (.stdout `3`, `none`, `3 true`, `one`, `none`, `seven 7`: `named?.clone()` of a map's `get` through an optional map reference, for a tuple present and absent, the one-chain form, a `String` and a struct of the program's own bound by a `let`), --both-settings ok; the probe already ran on the current binary (5c08991d) before any change, in today's syntax (`main` throws, `null` / `p` arms): it printed `3`; --filter clone 42 ok, optional 36 ok; test --std --filter grammar_ 21 ok (run with #2922, no compiler change since); no compiler change, so lower-std stays at its fixpoint; cargo fmt, clippy -D warnings clean; pre-push green
Deviation: no compiler change: the defect was already fixed on develop (issue comment: it passes since 0b1adbae); the commit that fixed it is not identified (`git log -600 --grep` on `optional reference` and `as_ref` found no fix of it); the test only pins and widens it, and its `Known defect` header is replaced
Found: none
Needs: none
Changelog: none
Issue: broke I13: the probe already passed on develop before this run (the issue's own comment says so); its original form no longer checks (`main` without `throws`, `Some`/`None` arms on a `T?`)
Friction: none
Body: The test moved from tests/known by `nikaia test --known` now carries a header that says what it pins instead of `Known defect`, and covers the one-chain form, an absent key, `String` and a struct of its own. No compiler or Rust change.
Files: tests/compiler/tests/a_clone_through_an_optional_reference_is_a_value.nika tests/compiler/tests/a_clone_through_an_optional_reference_is_a_value.stdout
Commit: A clone through an optional reference is a value, pinned for tuples, text and structs
Fixes: #2875
Reviewed: 73fca01011aae8d1c091af5f651a720dbb73258fd60de96e82cea9aaf5fcd7e2
Pushed: local a6c7fe3111f9f66f53d2639dd6d1a3ee8eff111e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
