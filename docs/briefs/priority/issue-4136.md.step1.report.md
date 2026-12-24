Result: done
Files: crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_throw_ending_a_function_that_returns_an_option_builds.nika tests/compiler/tests/a_throw_ending_a_function_that_returns_an_option_builds.stdout
Commit: compiler: a throw that ends a function returning T? takes no Some, so it builds (was Some(return Err(…)), NK1343)
Body: check_function_wrap_tail gave a tail of type never the wrap of the declared T?; a never tail now takes none. Found building std::net in Nikaia (#4136), where net_connected ends in a throw. The if/match tails that end in a throw were right and are tested alongside. The test failed before (NK1343, rustc: expected Result<Option<..>>, found Option<_>).
Part: #4136
Changelog: none
Reviewed: 6468e32bf6e613341e016a6ea66ee12d0fbe1964003b4acd8f66f7156eef18c1
Pushed: local 57e7118da8d7a7ab43b5aa881ee13fe63f4569f3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
