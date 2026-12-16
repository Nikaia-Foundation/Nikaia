Result: done
Gate: green
Tests: new tests/compiler/tests/contains_on_a_list_of_numbers_takes_a_sum.nika (.stdout `true` `false`), --both-settings ok; on the unfixed binary the same `numbers.contains(1 + 1)` drew NK1343 (rustc: expected `&_`, found integer; lowered `AsKey::as_key(&1 + 1)`); --filter contains 11 ok, list 356, text 352, view 414; cargo fmt, clippy -D warnings, pre-push green
Deviation: none
Found: none
Needs: none
Changelog: A list of numbers looked up by an operation, `numbers.contains(1 + 1)`, builds: the sum is bracketed under the borrow
Issue: found while building #2896, fixed in the same run as its own commit
Friction: none
Body: emit_core_args.nika: a lookup key of no known type (`lookup_keys`) written through `AsKey::as_key(&...)` is bracketed when it binds looser than a borrow (emit_arg_binds_looser_than_a_borrow, #1290). No new Rust: the .rs change is lower-std output.
Files: crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs tests/compiler/tests/contains_on_a_list_of_numbers_takes_a_sum.nika tests/compiler/tests/contains_on_a_list_of_numbers_takes_a_sum.stdout
Commit: A number looked up by an operation is bracketed under the borrow AsKey takes
Reviewed: 9f9ff51e19146ef8731a425b7b4f4dbce71abd7d2186b11ef30e9d7d2dedd64d
Pushed: local 7ef41df5b25a35186da429a6c399913b13cc1c98
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
