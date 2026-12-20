Result: done
Files: crates/nikaia-compiler/src/check_buildtime.nika crates/nikaia-compiler/src/check_program.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_buildtime.rs crates/nikaia-compiler/src/lowered/check_program.rs docs/specification/30-nikaia-tooling.md tests/compiler/tests/a_field_or_variant_declared_twice_is_refused.nika tests/compiler/tests/a_field_or_variant_declared_twice_is_refused.stderr
Commit: Refuse a field or a variant declared twice in the checker (NK1315, NK1317)
Body: Still reproduced on develop cd21c4cd0: `struct P { a: i64, a: String }` checked (exit 0) and ran into NK1343 (rustc "field `a` is already declared"); the same held for a variant's braces `A { x: i64, x: i64 }` (rustc "identifier `x` is bound more than once") and two variants `A` (rustc "the name `A` is defined multiple times"). Cause traced: no check walked a declaration's field names; only the literal's NK1172 existed. New `CheckState::names_declared_once` / `fields_declared_once` in check_buildtime.nika (beside NK1172 `a_field_written_twice`), called from the Struct and Enum arms of `check_program_program`: NK1315 at the second field (struct or variant braces), NK1317 at the second variant. Part III code table rows added beside NK1172.
Fixes: #3341
Pushed: local 3e6d905591f47b476bf43bfad37a0799aec72618
Tests: new tests/compiler/tests/a_field_or_variant_declared_twice_is_refused (struct field, variant field, variant twice; 3 refusals) passes --both-settings on the new binary and failed on $NIKAIA_OLD ("the program does not compile (rustc failed, not a refusal)"); lower-std fixpoint stable; clippy --all-targets clean; pre-push green except expectations: a_moving_field_taken_out_of_a_parameter_still_keeps_it and let_moved_read_again fail on $NIKAIA_OLD too (red on develop, not this change).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A struct, or an enum variant's braces, that declares one field twice is refused by the checker with NK1315, and an enum that declares one variant twice with NK1317, instead of reaching rustc as an internal error (NK1343).
Issue: complete
Owner: none
Comment: #3341 NK1316 of the reserved block NK1315-NK1317 was already taken (the unproved-checks warning over a `pub` field, ADR-prover-found-facts-v1 D3, in the spec and project_check.nika); this run used NK1315 (field declared twice) and NK1317 (variant declared twice), so NK1316 is not this issue's to release.
Friction: none
Disk freed: none (target/nikaia-project-tests 1.6G, / 33G free; new cache entry over 100 MB: rlib/df8bcfe6… 1528 MB)
Reviewed: 28483a2dca1d40dda68e9239d5c4149581fac81bd7b930a1d000e0a85bfd2086
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
