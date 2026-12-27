Result: done
Tests: `text_handed_to_a_path_option_is_the_path` failed with NK1343 on the unfixed compiler and passes now (moved into `tests/` by `nikaia test --known`); `nikaia test --both-settings --project tests/compiler --filter path --filter option --filter fs_`: 257 passed, 0 failed; about 40 probe shapes of options and parameters gave the expected output; the second `lower-std` changed nothing
Gate: green
Deviation: the fix is in the checker (`check_arguments` in `check_arguments.nika`), not in `emit_core_args.nika` where the issue suspected the cause; it also covers owned `fs::Path` and `fs::Path?` options and options of methods, which failed the same way
Found: none
Needs: none
Changelog: Text handed to an option of type `ref fs::Path`, `fs::Path` or `fs::Path?` is now taken as the path, as at a parameter, instead of stopping with an internal compiler error (NK1343).
Issue: wrong I7: the suspected cause named the emitter (`emit_core_args.nika`), but the checker's option step noted no wrap for text handed to a path option
Owner: none
Comment: none
Friction: the first probe matrix was wasted because a method's options were written after a `,` instead of a `;`, and clippy ran twice because `head` cut off its verdict the first time
Pushed: local 9e873ccaa06fc76eae6db60307a7de914248b0e6
Commit: Text handed to an option that asks for a `fs::Path` is made one (Fixes #4887)
Files: tests/compiler/tests/known/text_handed_to_a_path_option_is_the_path.nika tests/compiler/tests/known/text_handed_to_a_path_option_is_the_path.stdout crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arguments.rs tests/compiler/tests/text_handed_to_a_path_option_is_the_path.nika tests/compiler/tests/text_handed_to_a_path_option_is_the_path.stdout

> Text handed to an option that asks for a path now works, so *text handed to an option of type `ref fs::Path` reaches rustc* (#4887) is finished. It is committed locally as "Text handed to an option that asks for a `fs::Path` is made one (Fixes #4887)", and nothing is left to do.
> 
> **What works now:** `g(p: "y")` compiles and runs. The defect was wider than the issue says: it also hit owned `fs::Path` options, `fs::Path?` options and options of methods. It happened with a literal, a name, a field, a call's result, an `f"…"` or an `if`, and all of these work now.
> 
> **Cause:** it was not in `emit_core_args.nika`, as the issue suspected, but in the checker. `check_arguments` in `check_arguments.nika` took text for a value that already fits a path, so it never noted the conversion that a parameter gets. It now notes the same one (ADR-319 D2). No Rust was written by hand.
> 
> **How I checked it:**
> - **Test:** `text_handed_to_a_path_option_is_the_path` was committed first as a known defect and failed with NK1343 on the old compiler. It passes now, and `nikaia test --known` moved it into `tests/`.
> - **Related tests:** all 257 tests with `path`, `option` or `fs_` in their name pass under both settings.
> - **Other checks:** clippy and pre-push are green, including its 1332 expectation tests. A second `lower-std` changed nothing.
> 
> **Unchanged behaviour:**
> - **Still refused:** a `String?` handed to a `fs::Path?` option (NK1106) is refused, as it is at a parameter (NK1102). A number handed to a path option is refused too.
> - **Options and parameters differ in one case:** if a function hands its path back, as in `fn keep(p: fs::Path = "x") -> fs::Path { return p }`, then using `s` after `keep(p: s)` gives NK2105 with the advice to write `s.clone()`. The same function with a plain parameter only borrows `s`. `String` options give the same refusal, so I left it alone.
Supervisor: 2026-12-27: auto-accepted (Result/Deviation as written)
