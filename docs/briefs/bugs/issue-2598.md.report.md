Result: done
Files: crates/nikaia-std/src/compiler/check_values.nika crates/nikaia-std/src/compiler/check_takes.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_takes.rs crates/nikaia-std/src/compiler/lowered/check_values.rs tests/compiler/tests/an_optional_part_of_a_loan_is_copied_with_a_question_mark.nika tests/compiler/tests/an_optional_part_of_a_loan_is_copied_with_a_question_mark.stderr tests/compiler/tests/a_tuple_a_lending_walk_hands_is_only_borrowed.stderr
Commit: NK2106's help copies an optional part as `p.b?.clone()`
Body: `a_part_of_a_loan_handed_over` (check_values.nika) wrote `{path}.clone()` whatever the part's type, and on a `Bytes?` that form is NK1125's. It now takes the part's `Ty` from `hands_over_path_of` (check_takes.nika) and writes it through `a_copy_said`, which already wrote `?.clone()` for NK2105. Probe: `struct Holder { b: Bytes? }` / `fn size(b: ref Bytes) -> i64 { return b.len() }` / `fn field(h: ref Holder) -> i64 { return size(h.b ?? Bytes([])) }`. Before, the help was `h.b.clone()`; now it is `h.b?.clone()`, and `size(h.b?.clone() ?? Bytes([]))` prints 0 (the supervisor's decision on #2598). The cause was traced: the help string in that function.
Fixes: #2598
Tests: the new tests/compiler/tests/an_optional_part_of_a_loan_is_copied_with_a_question_mark fails on $NIKAIA_OLD (help `h.b.clone()`) and passes on the new build (--both-settings); a_tuple_a_lending_walk_hands_is_only_borrowed.stderr re-recorded (`p.1.clone()` -> `p.1?.clone()`, its p.1 is a `Bytes?`); pre-push green, expectations green (822 tests); lower-std fixpoint stable (rebuild was a no-op); clippy not run, since only lowered Rust changed (3 lines)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: NK2106's help names an accepted copy for an optional part: `h.b?.clone()`, not `h.b.clone()`, which NK1125 refuses.
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 1.3G, disk 9.0G free, no new entry over 100 MB)
Reviewed: 36b61249ce0e1189bde266613715cd6a82127ef5f8c20ee01e8ca8a7d3b25d90
Pushed: local b401f9a139b6cfe8f378ebb75d59ca316243f285
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
