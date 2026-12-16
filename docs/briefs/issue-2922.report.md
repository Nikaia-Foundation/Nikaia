Result: done
Gate: green
Tests: new tests/compiler/tests/a_sequence_handed_to_a_generic_function_is_refused.nika (.stderr: four NK1102, `hand(xs.iter().map(...))`, `pass(Holder { v: xs.iter().map(...) })`, `hand(xs.par_iter(within: ...))`, `hand(io::lines().filter(...))`; `hand(ys)` of a collected list still passes), --both-settings ok; on the pre-fix binary (efa952e9) the issue's three probes still drew NK1343 (`Receiver` not `Sync`; `xs` does not live long enough, twice); --filter generic 29 ok, seq 12 ok, iter 191 ok, walk 80 ok, par 527 ok, lazy 0, chain 35 ok; test --std --filter grammar_ 21 ok; lower-std (std unchanged, no refusal) fixpoint holds; cargo fmt, clippy -D warnings clean; pre-push green
Deviation: the refusal is NK1102 (the code par_iter_to_a_function.nika's call-site refusal of a `Par` argument draws), with its own message naming ADR-105 D4; no new code was taken
Found: none
Needs: none
Changelog: A sequence (`Seq` or `Par`) handed to a function of the program's own through a type parameter, bare or inside a generic struct, is refused by the checker with NK1102 (ADR-105 D4), where rustc refused the output (was NK1343)
Issue: fits I1-I13; I7 confirmed: the suspected check_arguments.nika had no case for a type variable bound to a sequence
Friction: none
Body: check_arguments.nika: in the argument loop of a call to the program's own function, a parameter whose declared type names a type variable (check_arguments_names_a_var: bare, or inside a named type, tuple, option or pointer) given a value whose type is or holds a `Seq` (check_arguments_holds_a_sequence) is refused with NK1102, the note citing ADR-105 D4 and the help `.collect()`. No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arguments.rs tests/compiler/tests/a_sequence_handed_to_a_generic_function_is_refused.nika tests/compiler/tests/a_sequence_handed_to_a_generic_function_is_refused.stderr
Commit: A sequence handed to a function of the program's own through a type parameter is refused
Fixes: #2922
Reviewed: 6d5c93dd90f243bec4ee29960e8ed694adef4eb5ca7bfab99c583d7e5c93a8d0
Pushed: local 5c08991d723b092a7c5e3809a769a5a81a6608eb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
