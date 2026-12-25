Result: done
Files: crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/bytes_a_mapping_handed_to_a_method_that_reads_it_is_lent.nika tests/compiler/tests/bytes_a_mapping_handed_to_a_method_that_reads_it_is_lent.stdout tests/compiler/tests/views_a_result_from_a_lent_list_and_a_struct_handed_over_names_one_lifetime.nika tests/compiler/tests/views_a_result_from_a_lent_list_and_a_struct_handed_over_names_one_lifetime.stdout
Commit: A mapped file handed to a method that reads its Bytes is lent, and a result from a lent list and a struct handed over names one lifetime (both were NK1343)
Part: #4602
Body: Two defects the benches of #4602 met. (1) A `fs::map` value handed to a method whose `Bytes` parameter is only read was written `(&b).bytes()` where the method takes `&[u8]` (benches/brc/fast-unsafe.nika did not build, so the 1BRC bench stopped); it is lent, as an argument of a function is. (2) `fn f(ps: Vec[P], one: P) -> Vec[P]`, `P` holding text of either kind, lent list and struct handed over, a method too, lowered with `'_` in the result; it names one lifetime over both. One commit, since both change lowered.rs and nikaia.proofs.
Tests: both new tests pass and fail with NK1343 on the unfixed compiler ($NIKAIA_OLD); tests/compiler filters views_, view_, text_, struct_, lent, bytes_a_, fs_a_, tether, borrows green; clippy green; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A mapped file handed to a method that only reads its `Bytes` compiles, and so does a function whose result holds views from a lent list and from a struct handed over.
Issue: complete
Friction: none
Reviewed: 311bd78cb7241315ebd83f88320650f275d306629f25eb11b1de72aef400a1b6
Pushed: local 1d30a6b05cb186352368c125b63469351191bf94
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
