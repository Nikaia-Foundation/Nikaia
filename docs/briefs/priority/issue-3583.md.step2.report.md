Result: partial
Files: crates/nikaia-compiler/src/check_boundary.nika crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_boundary.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/named_steps.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_match_over_a_for_mut_element_hands_a_part_to_a_mut_parameter.nika tests/compiler/tests/a_match_over_a_for_mut_element_hands_a_part_to_a_mut_parameter.stdout
Commit: A match over a for mut element binds its parts in place
Body: Met while building #3583. ADR-views-v5 D25 makes the element of a `for mut` a `let mut` view, and D18 has that take and give back as a `mut` parameter does, but a `match` over one typed its parts as views, so handing a part to a `mut` parameter was refused (NK1102). It is matched as a place in a `mut` parameter now.
Part: #3583
Pushed: local 20be5b9fae31eaa3a4b09f038825c8888a1b38fa
Tests: a_match_over_a_for_mut_element_hands_a_part_to_a_mut_parameter (fails on the old binary with NK1102 and NK1171); filters mut_, match_, _match, for_mut, element, view; expectations (1028); lower-std fixpoint, clippy, fmt
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An arm of a `match` over a `for mut` element, a field of it or a `let mut` view changes the parts it binds in place, also through a `mut` parameter.
Issue: complete
Friction: none
Reviewed: 63130a3b5aa4598a030419d6c4c44d2a8e2fe090fab4cada609802b64cd3c24c
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
