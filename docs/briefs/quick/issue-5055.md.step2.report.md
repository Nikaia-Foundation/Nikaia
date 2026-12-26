Result: partial
Files: crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_fallback_that_jumps_on_one_way_leaves_the_function.nika tests/compiler/tests/a_fallback_that_jumps_on_one_way_leaves_the_function.stdout
Commit: A fallback of `??` that jumps on one way only leaves the function, not the fallback
Changelog: `a ?? if c { 7 } else { return 100 }` returns 100 from the function. It took 100 as the value of the `??` and went on, or was an internal compiler error where the types differ. The same for a `match`, a block, `break` and `continue`.
Part: #5055
Reviewed: 4d292ded9403328bbb4e34123a1359a903b96b1fafdcbaa0c446fc9e4f447159
Pushed: local e149253285dafd0e4a2dce82ba6d5e5fb1786a21
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
