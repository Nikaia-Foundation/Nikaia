Result: done
Files: tests/compiler/tests/an_unannotated_mutable_literal_passed_to_an_optional_string_builds.nika tests/compiler/tests/an_unannotated_mutable_literal_passed_to_an_optional_string_builds.stdout tests/compiler/tests/an_unannotated_mutable_literal_passed_to_an_optional_string_builds.stderr
Commit: Test: an unannotated let mut of a literal passed to String? builds
Body: The defect no longer reproduces at HEAD 30ba84d51. I added the issue's probe to check_places.nika in a git-archive copy of HEAD and ran lower-std --sysroot on it. A view parameter lowered to Option<&'static str> with a &'static str binding. check_refusal's owned help: Option<Text> lowered to String::from("a") plus Some(help), both for literal-only and for f-string reassignments. A two-file package and single-file programs of the same shapes also build and run. This commit adds a regression test program for the three shapes; there is no code change.
Fixes: #2831
Pushed: local c6534d77f598a69e82d10448f09143c2f3656e72
Tests: the new test passes under nikaia test --both-settings; it is a guard, not a fails-before test (it passes on HEAD's compiler, since there was nothing to fix); pre-push green
Gate: green
Deviation: To build 1 was not built: the lowering already gives the binding the type its use needs. To build 2 is a tests/compiler program built and run by nikaia test, not a lower-std run, because a lower-std run takes 6 minutes on a scratch copy; text tiers are shared through text_tiers::refine_with.
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the text tier of lower-std gives the unannotated literal binding the type its use needs at HEAD; the E0308 is gone (the probe lowered in a scratch sysroot gives Option<&'static str> or Some(String) consistently)
Friction: a lower-std --sysroot run on a scratch copy took 6m20s just to read four lowered functions
Disk freed: 58M (my scratch sysroot copy); target/nikaia-project-tests is not there; / has 53G free; no new cache entry over 100 MB
Reviewed: 75a3ee8b6e748318bd29f0f90511594504cfe71aa9e54083b63177b29080bb17
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
