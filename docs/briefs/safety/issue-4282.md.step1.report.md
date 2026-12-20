Result: partial
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_write_through_a_pointer_moves_the_keep_after_it.nika tests/compiler/tests/a_write_through_a_pointer_moves_the_keep_after_it.stdout tests/compiler/tests/a_write_through_a_pointer_moves_the_keep_after_it.stderr
Commit: Raw pointers: taking one with raw::address_mut and a write through it move a late put after them
Body: buffers.nika: `raw::address_mut(place)` (and `raw::with_address_mut`) and `p.write(v)` through a pointer the walk holds into a local (a `let` of `raw::address`/`address_mut`, the tail of an `unsafe` block, or `offset`/`reading`/`writing`/`cast` of one) count as a change of that local (ADR-pointers-v1 D5), so its put into the keep lands after them and the lowered Rust no longer borrows `xs` mutably after it moved (NK1343 before).
Part: #4282
Changelog: Raw pointers: a buffer whose view outlives the function moves into the keep after a write through a pointer into it, not before (ADR-pointers-v1 D5)
Reviewed: cb94b53c866217fdb2fddb03cf3d10118517bde5d755b418aa3dd08154639e96
Pushed: local aebaca46a99ad72d567a3813cf786e52c9b86a74
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
