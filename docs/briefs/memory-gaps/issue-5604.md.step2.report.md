Result: partial
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs tests/compiler/tests/known/a_receiver_lent_on_through_a_chain_is_kept_once.nika tests/compiler/tests/known/a_receiver_lent_on_through_a_chain_is_kept_once.stdout tests/compiler/tests/a_receiver_lent_on_through_a_chain_is_kept_once.nika tests/compiler/tests/a_receiver_lent_on_through_a_chain_is_kept_once.stdout tests/compiler/tests/a_text_a_method_lends_of_an_inner_blocks_temporary_is_kept.nika tests/compiler/tests/a_text_a_method_lends_of_an_inner_blocks_temporary_is_kept.stdout
Commit: A receiver lent on through a chain of calls is kept once
Body: The probe of #5604 already passes (since 2645cd941a, `Fixes #3829`, by its code and the order of the commits, not by a build of it), and a test pins it. In the same area, `made().me().label()` put its receiver in the keep twice, as the receiver bound first and as the receiver itself; a call answering `ref T` now also says which struct the next method is called on.
Part: #5604
Gate: green
Changelog: A text cut from a struct that a method lends on, `made().me().label()`, keeps the struct once and compiles.
Reviewed: aefc174e566116992fecf7b80134e50bf253f504c16e572cdedc521c6be0bb6b
Pushed: local 2da4da6a5b81f1756c996ed54b269e2feb0c8d4a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDucKZYQzVaLZRap4Fo
