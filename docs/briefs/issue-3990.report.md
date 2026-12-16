Result: done
Gate: green
Tests: new tests/compiler/tests/a_list_handed_to_a_mut_parameter_holds_no_handles.nika (.stdout `1` and `a2 own`: the issue's probe, then a `mut` parameter that pushes a literal of its own), --both-settings ok; on the pre-fix binary (5d3ee437c) the probe drew NK1343 (`&mut List<&str>` found `&mut List<Held<Shared[Keep]>>`); --filter held 28 ok, list 354 ok, mut 179 ok, view 414 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds (third run no change); cargo fmt, clippy -D warnings clean; pre-push green
Deviation: none
Found: none
Needs: none
Changelog: A list that holds its views across a loop that drops entries, handed to a `mut` parameter, compiles: the keep plan no longer holds such a list one handle per buffer, so the callee takes it as the list of views it is (was a rustc error, NK1343)
Issue: fits I1-I13; the decision's place (buffers.nika, the keep plan) held: decide_source's `shedding` took the list as a keeper that drops entries, so held_one_per_buffer made it `Held`
Friction: none
Body: buffers.nika: BufferWalk gains `lent_mut`, the locals handed whole to a `mut` parameter of a function whose contract (own or library) names it in `Signature::mutable`, noted by `note_lent_mut` from call_origins; decide_source leaves such a keeper out of `shedding`, so its source goes into the frame's keep (D12, supervisor decision on #3990) and `plan.element_keepers` never names it. nikaia.proofs is lower-std's record of buffers.nika. No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_list_handed_to_a_mut_parameter_holds_no_handles.nika tests/compiler/tests/a_list_handed_to_a_mut_parameter_holds_no_handles.stdout
Commit: A list that drops its views, handed to a mut parameter, is held by no handle per buffer
Fixes: #3990
Reviewed: 7adc339e5613550d0baf095754a5576fbfcf9cb6f48fc5e01194ea6de3902811
Pushed: local efa952e935cf9f68cbb5836cc57aae6fbc47bef5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
