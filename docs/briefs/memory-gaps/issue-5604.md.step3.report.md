Result: partial
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_name_given_views_in_a_loop_and_beside_it_holds_each.nika tests/compiler/tests/known/a_name_given_views_in_a_loop_and_beside_it_holds_each.stdout tests/compiler/tests/a_name_given_views_in_a_loop_and_beside_it_holds_each.nika tests/compiler/tests/a_name_given_views_in_a_loop_and_beside_it_holds_each.stdout
Commit: A name given views in a loop and beside it holds each of them
Body: A name or a list fed in a loop held one keep per buffer, and a view put into it beside the loop stayed a plain `&str`: two kinds of value in one place, NK1343. `decide` now decides the sources again with that keeper holding every buffer it views, or, where one cannot be held so, with the frame's keep for all.
Part: #5604
Gate: green
Changelog: A name or a list given a view of text in a loop and another beside it compiles; each view keeps its own text (#5604).
Reviewed: c86c79fea2f23de43d199ee7737beaf114a77855ed58eb30df55906a91e4f66d
Pushed: local f5929cf6930df0f7695d6c4cb1024efcda11a9ce
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDucKZYQzVaLZRap4Fo
