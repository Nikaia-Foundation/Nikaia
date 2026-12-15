Result: done
Files: crates/nikaia-std/src/compiler/check_fields.nika crates/nikaia-std/src/compiler/lowered/check_fields.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/safe_field_of_a_copied_option_lends.nika tests/compiler/tests/safe_field_of_a_copied_option_lends.stdout
Commit: check: a safe field of a `T?` member that copies is read through a lent receiver (ADR-278 D18)
Body: `m.t?.flag ?? false` with `t: Flags?` and `flag: bool?` emitted `m.t.and_then(|it| it.flag)` with no `.as_ref()`, so a second read of `m.t` drew rustc's "use of moved value: `m.trust`" (NK1343); `a_safe_reach`'s Nullable branch now records the reach as copied when the held type copies, as the plain-member branch does. Found while building #2602 item 4 (the manifest struct reads `m.trust?.stdin` and `m.trust?.args`). The test fails with NK1343 on the binary before the fix.
Tests: safe_field_of_a_copied_option_lends, --filter safe_ (9), --filter optional_chain (3) --both-settings pass; nikaia test --std --filter toml 6 passed; lower-std fixpoint clean; pre-push green
Gate: green
Changelog: check: reading a field through `?.` of an optional member whose type copies (`m.trust?.stdin`) no longer moves the member
Reviewed: c75478745ff524cb990de57cd2947d7b4b5970c6dd042e1b14c5053d857b7857
Pushed: local dcbf60c2927eec05c5ad1154e83fd976690eccff
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
