Result: done
Files: tests/compiler/tests/a_field_walk_is_copied_for_its_own_type_parameter.nika tests/compiler/tests/a_field_walk_is_copied_for_its_own_type_parameter.stdout
Commit: A test pins that a field walk is copied for its own type parameter, with others beside it
Body: The defect was already fixed on `develop` by "A function walks the shape of every type parameter it bounds, in methods too" (2026-12-24, for #4711), which reached the library lane after the run of #5162 that filed this. That commit added `check_core_walk_argument`, which finds the argument by the parameter's type instead of taking the first. No compiler change here, only the test: the walked parameter first, in the middle and last, its type and the other's swapped, behind a list, handed on to another walk, and in a method.
Fixes: #5302
Tests: both probes of the issue run on the lane's HEAD print 1 as expected; on a binary of f2278f91bb, which lacks the fix, the first prints 0 and the second is NK1343 "cannot find type `A` in this scope", as the issue says; the new test's program fails there too (NK1343) and passes on HEAD at both settings. The same calls across two files and across two packages were run by hand and are right. warnings.nika and pre-push green; no compiler source changed, so no build, lower-std or clippy.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none; target/nikaia-project-tests 8.4G, 14G free on /, no new cache entry over 100 MB
Reviewed: f973b72baa5118f6d86f1a5d94f0dfab3918dbbf36b03fb2036f5d5c1784011d
Pushed: local 99eed85809585957b6e91a2b608af40e8d1e8fb2
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
