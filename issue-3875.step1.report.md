Result: done
Gate: green
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_name_handed_to_a_keeper_before_a_return_is_moved.nika tests/compiler/tests/a_name_handed_to_a_keeper_before_a_return_is_moved.stdout
Commit: Move a name handed over right before a return instead of lending it
Changelog: A local handed whole to a parameter in an `if` or a `match` arm that ends with `return`, and again after it, is moved at both calls; the call before the `return` lent it, the parameter became text of both kinds, and Rust refused the code with E0597 where the callee keeps it.
Part: #3875
Tests: a_name_handed_to_a_keeper_before_a_return_is_moved (new, --both-settings, ok; NK1343 E0597 "`name` does not live long enough" on the binary built from HEAD e87709a97 before the fix)
Reviewed: 826565a73c5c31e6be70e3996b842156b1b8789f1ba1a7efbacd0a617745b17c
Pushed: local 39c004c1e21437dc5c9a9210f878105eaeb1f503
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
