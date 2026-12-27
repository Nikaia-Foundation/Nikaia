Result: done
Files: crates/nikaia-compiler/src/check_walked.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_walked.rs tests/compiler/tests/a_packages_field_walk_is_named_by_its_path.nika tests/compiler/tests/a_packages_field_walk_is_named_by_its_path.stdout tests/compiler/tests/known/a_packages_field_walk_is_named_by_its_path.nika tests/compiler/tests/known/a_packages_field_walk_is_named_by_its_path.stdout
Commit: A package's field walk is named by its path in what the checker says of a call
Body: The issue's NK1230 was already gone: "A function that walks a type is called from another package" (ed9f95fbdd, 2026-12-24, for #5012) makes the calling package write the copy, and it was not in the history of the #5162 run that filed this. The probe gives NK1233 and 1. What was left in the same call: the checker named the function `lib__walked`, the name of its copy, in NK1233, NK1101, NK1102 and NK2605. Traced: the call is rewritten to the copy's name before the check, and each message prints that name. `check_walked_settle` now writes the path, `lib::walked`, in every finding's message, notes, help and label texts (`check_walked_copies_by_path`), only where the file has findings and the package holds copies. The test pins both, the call with brackets and the names. No Rust written by hand.
Fixes: #5304
Tests: the test was committed first as a known defect, failed on the unfixed compiler (names only; its call already ran) and was moved into tests/ by `nikaia test --known`; tests/compiler filters field_walk, another_package, shape_walk, another_file, brackets, takes_types, typed, copies, private at both settings 155 green; `it` grammar/generic/check:: 223 green; clippy, fmt, lower-std fixpoint, pre-push (expectations 1252) green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: What the checker says about a call of another package's function that walks a type's fields names it by its path, `lib::walked`; it showed the name of the calling package's copy, `lib__walked` (NK1233, NK1101, NK1102, NK2605).
Issue: wrong I7: the brackets are not read as an index on develop, the probe passes since ed9f95fbdd (#5012), which the filing run's history lacked
Owner: none
Comment: #5303 Its probe, `one[P](P { a: 1 })` in one file, gives NK1233 and prints 1 on 7fcc909bfc and on the build for #5304, so it looks fixed already; what is left there is to name the fixing commit and pin it with a test.
Friction: none
Disk freed: none; target/nikaia-project-tests 8.7G, 12G free on /, 1 new cache entry over 100 MB (rlib, 1891 MB)
Reviewed: 091e942dab7ee4edba6d44c4e34ea6a0ca0cf2717ded4f696ad11b0af2da10f3
Pushed: local 979cddbfb787b9057040c80337137b0295950feb
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
