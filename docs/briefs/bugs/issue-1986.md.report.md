Result: done
Files: crates/nikaia-std/src/compiler/check_expect.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_function.nika crates/nikaia-std/src/compiler/check_overflow.nika crates/nikaia-std/src/compiler/emit_exprs.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_expect.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_function.rs crates/nikaia-std/src/compiler/lowered/check_overflow.rs crates/nikaia-std/src/compiler/lowered/emit_exprs.rs tests/compiler/tests/a_text_literal_into_an_optional_path_field.nika tests/compiler/tests/a_text_literal_into_an_optional_path_field.stdout
Commit: Text into an fs::Path? slot is the Path made from it, in its Some
Body: check_wrap_for gets FactWrap::PathSome (Some(PathBuf::from(..))) and PathViewSome (Some(Path::new(&..)), a lent fs::Path? parameter) for text into fs::Path?, emitted in emit_around_held and kept by check_function_wrap_tail; expect_type accepts text into fs::Path?, so let, return, tail and assignment (NK1103/NK1104/NK1105 on HEAD) work as for plain fs::Path; the argument form (given("y") lowered to Some("y"), NK1343) is fixed too.
Fixes: #1986
Pushed: local dbed9fd2ee292bd0577015d65ae0b730253eb373
Tests: new tests/compiler/tests/a_text_literal_into_an_optional_path_field passes --both-settings; it fails on the unfixed compiler (NK1103, NK1104 x2, NK1105, and NK1343 for field/argument); 34 path tests of tests/compiler (filter *path*) pass --both-settings; cargo fmt, pre-push green; lower-std fixpoint clean.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Text into an optional path: a text literal or text value where an fs::Path? is asked (field, argument, let, return, assignment) is now the Path made from it in its Some, instead of an internal error from rustc (NK1343) or a mismatch refusal.
Issue: complete; the let/return/assignment refusals (NK1103/NK1104/NK1105) and the lent-argument form were not named in the issue and are fixed by the same change
Owner: none
Comment: none
Friction: none
Disk freed: none (cache target/nikaia-project-tests 557M kept, / 18G free; no new entry over 100 MB)
Reviewed: da2c5ec60086aa2018f78f4e1a957f0062166d28d6d2fe60cdcd8801391e9f67
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
