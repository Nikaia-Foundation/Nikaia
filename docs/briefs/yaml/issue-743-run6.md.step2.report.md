Result: partial (left of #743: D8, cuts at proven positions without Rust's check; item 2, text `[..]` removed; positions followed across parameters and results; migration of tests/language indexing/sequence_shapes)
Files: crates/nikaia-std/src/compiler/check_collect.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_collect.rs tests/compiler/tests/text_pos_is_no_field.nika tests/compiler/tests/text_pos_is_no_field.stderr
Commit: A position is no field: a struct field of type text::Pos, or holding one, is NK1284, and the help names text::Cursor (ADR-374 D6)
Part: #743
Body: collect_struct (check_collect.nika) refuses each struct field whose declared type holds `text::Pos` (`text::Pos`, `text::Pos?`, `Vec[text::Pos?]`); a `text::Match` field stays allowed, since ADR-374 D6 names only the position. No struct in the repository holds one.
Pushed: local 47dcf4ee54a7825fdc01c9e8f696388d45375ed4
Tests: tests/compiler text_pos_is_no_field (two NK1284; the old binary accepted it and printed `ab 0`); --both-settings --filter text_/field/grammar: 396 passed; lower-std fixpoint holds; clippy -D warnings, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A struct field of type `text::Pos`, or of a type holding one, is refused with NK1284; a scanner holds a `text::Cursor` instead (ADR-374 D6).
Issue: broke I8: the issue still holds several runs of work (D8, item 2, positions across functions, the tests/language migration)
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.3G, / 13G free, no new cache entry over 100 MB)
Reviewed: 82aedfe8e7efba2b4ec745b3efa79ee94d5cb2ad06fc2539f680b5d9f9c5da8f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
