Result: done
Files: crates/nikaia-compiler/src/foreign.nika crates/nikaia-compiler/src/lowered/foreign.rs tests/compiler/tests/a_block_in_the_head_of_a_loop_pauses.nika tests/compiler/tests/a_block_in_the_head_of_a_loop_pauses.stdout
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: A block in the head of a loop pauses its function
Body: `statement_blocks` (foreign.nika) walked a loop's body but not the blocks of its iterator or condition, nor a `for`'s `catch`, so a pausing call there left the function around it plain below, with an `.await` in it.
Part: #5263
Gate: green
Changelog: A call that pauses may stand in a block in a loop's head, `while (if i > 1 { slow(i) } else { 0 }) < 9`, or in a spread there. It was an internal compiler error.
Reviewed: 67a94e23ec6382474d62acea8bf0a9ebd98e3f659f28a61b251d3f9aa5986d39
Pushed: local e77c550202eda5bf4014b9f9f563fd935f80b07c
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
