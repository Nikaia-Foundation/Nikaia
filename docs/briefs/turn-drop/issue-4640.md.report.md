Result: done
Files: crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_function.rs tests/compiler/tests/a_function_that_builds_a_tree_draws_no_name_warning.nika tests/compiler/tests/a_function_that_builds_a_tree_draws_no_name_warning.stderr tests/compiler/tests/a_function_that_builds_a_tree_draws_no_name_warning.stdout
Commit: emit: the copy of a function that is handed the running block draws no name warning
Body: The twin `NAME__here` is written with #[allow(non_snake_case)]. The other function suffixes (per type, per field, per comptime value, `__atomic`) already pass the condition above it. The attribute stands on the twin only, so a name the program itself wrote in another case still draws its own warning.
Fixes: #4640
Tests: the new test fails on the unfixed compiler (warning on `make__here`) and passes; the issue's probe as a project (depth 3 instead of 18) builds without a warning; nikaia test --filter tree, box, _turn_, one_function_two 69 passed; lower-std at its fixpoint; clippy -D warnings clean; pre-push green (expectations 990 tests). The full suite was not run.
Gate: green
Deviation: none
Found: a binding or parameter that shadows a lowercase `comptime` is warned about under a name the program never wrote. Probe, `nikaia run b.nika`: `comptime limit = 3\n\nfn twice(limit: i64) -> i64 {\n	return limit * 2\n}\n\nfn main() throws {\n	println(f"{limit}")\n	let limit = 4\n	println(f"{limit} {twice(limit)}")\n}` prints `3` and `4 8`, and warns twice "Variable `limit__nikaia_local` should have a snake case name", at `fn twice` and at `let limit = 4`; expected: no warning on these two names, as ADR-327 D17 has it for `make__here` (a name the compiler chose; the program wrote `limit`). Traced: `emit_local_name` in crates/nikaia-compiler/src/emit_misc.nika appends `__nikaia_local`, whose double underscore rustc's non_snake_case lint refuses
Needs: none
Changelog: A function that builds a tree is no longer warned that `NAME__here`, the compiler's own copy of it, is no snake case name
Issue: complete
Disk freed: none; target/nikaia-project-tests 5.4G; / /dev/vda 252G 31G 39G 45%; new entries over 100 MB: rlib/e0a26771 439 MB, build-time/4f5e82b2 408 MB
Friction: none
Reviewed: b0c42de766b12dd909239d8d0c46ca3c4cf65aace33685112a1bf926a4ba562c
Pushed: local 1aa40f807be142052f939c870686f87c09940175
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgw7tLqSj3m1jytJAh
