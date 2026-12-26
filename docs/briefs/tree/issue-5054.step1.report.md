Result: partial
Files: crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs tests/compiler/tests/an_option_made_in_the_call_is_bound_before_it_is_opened.nika tests/compiler/tests/an_option_made_in_the_call_is_bound_before_it_is_opened.stdout 
Commit: An option made in the call is bound before it is opened
Body: An argument that reads what its call changes is bound before the call. Where it makes an option of its own (`say(out, out.text(4))`, `text` giving a `String?`), the `let` held `(made()).as_deref()`, a view of a value that ends with the `let`, and rustc refused it (NK1343). The `let` now binds the option, and the call opens it.
Changelog: An argument that makes an option of its own and reads what the call changes builds.
Part: #5054
Gate: green
Reviewed: 147a441f50d3997e09e36a7bbdc0b32eb5a11321add8785ea9bd8c8c9eb0c4c9
Pushed: local 5779116f1f79466903127976c7145922fe71680b
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwjcuwyqY9HL6hq1Uj
