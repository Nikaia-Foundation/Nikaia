Result: done
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_lent_list_copy_extends_a_list_of_mixed_text.nika tests/compiler/tests/known/a_lent_list_copy_extends_a_list_of_mixed_text.stdout tests/compiler/tests/a_lent_list_copy_extends_a_list_of_mixed_text.nika tests/compiler/tests/a_lent_list_copy_extends_a_list_of_mixed_text.stdout
Commit: Hand a copy of a lent list over item by item into a mixed list
Body: `out.extend(known.clone())` of a `ref Vec[String]` (or a lent set, or a lent struct's list field) into a list a `push` of static text makes mixed was NK1343 (rustc: Iter<Text> yields &Text, not &EitherText). Cause: a `ref` container is not followed (`container_of` is null for views), so `extends_linked` is false, nothing links, and `extend` never wraps. text_tiers.nika `put_into_container` now hands a list copy (`a_list_copy`) over as items, like a walk (#4323); emit_core_calls.nika's collection_clones case sees through the `either_items()` wrapper and writes `.iter().cloned().either_items()` (new `emit_core_extend_copy`). Expected 4/x,y,x,y/2/?,?/?,z/?,f by ADR-collections-v4 D4 and ADR-text-representation-v2 D16.
Fixes: #4345
Tests: new tests/compiler a_lent_list_copy_extends_a_list_of_mixed_text (known defect committed first, moved by test --known) passes --both-settings and fails with NK1343 at lines 20 and 28 on $NIKAIA_OLD; it text_tiers:: 56 ok; tests/compiler --filter extend 19 ok, --filter either 27 ok; lower-std fixpoint stable; clippy clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Extending a list of mixed text with a copy of a lent list (`out.extend(known.clone())`) no longer stops with an internal compiler error.
Issue: wrong I7: `extends_linked` returns false for a `ref Vec[String]` parameter (`container_of` is null for a view type), so no link is made at all; the real gap was that `extend` hands over only walks, not a list copy
Friction: none
Disk freed: none (cache target/nikaia-project-tests 5.4G, / 18G free; new entries over 100 MB: rust-library-splice/2e76… 873 MB, rust-library-user/2e76… 913 MB)
Reviewed: 553ab6cb0dbb28b8eb0d7f63376c4c29724c0d9eb211d32e2d4f693d78830ddd
Pushed: local 73e588647a931b1d742f43e53acf002a0d2dad53
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
