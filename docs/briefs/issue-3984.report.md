Result: done
Gate: green
Tests: new tests/compiler/tests/text_bytes_bound_in_an_arm_block_are_copied_when_handed_back.nika (.stdout `3 -1` / `4 -1`; the `if` arm block and the `match K::kind { Text => { let b = key.bytes; b } }` arm block), --both-settings ok; the `if` form drew NK1343 (`&[u8]` into `Bytes`) on the pre-fix binary (a35b2b86a), probed before the change, no stashed run (shared checkout); --filter bytes/match/return/text 541 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds (third lower-std no change, build up to date); cargo fmt, clippy -D warnings clean
Deviation: the new set lives in CheckFlow (check_flow.nika, built by CheckFlow::start) rather than beside text_bytes_lets in CheckState, whose initialiser is hand-written Rust (crates/nikaia/src/check/core.rs): no Rust touched
Found: none
Needs: none
Changelog: Text bytes bound by a `let` in an arm block and handed back owned (`if c { let b = key.bytes; b } else { null }` into `Bytes?`) are copied into a `Bytes` of their own (was NK1343)
Issue: fits I1-I13; I7 confirmed: a_text_bytes_name looked the leaf's `let` up by name at the `return`, where the arm block's binding is out of scope
Friction: none
Body: check_core_expr.nika: a read of a name whose binding is a text-bytes `let` (text_bytes_lets) is recorded by its node in the new CheckFlow.text_bytes_reads (check_flow.nika). check_arm_leaves.nika (a_text_bytes_view): a variable leaf is a text-bytes view where its read was recorded, before the name lookup, so the leaf walk of check_core_returns marks it kept_text_bytes and it is copied (`Bytes::from`). No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_flow.rs tests/compiler/tests/text_bytes_bound_in_an_arm_block_are_copied_when_handed_back.nika tests/compiler/tests/text_bytes_bound_in_an_arm_block_are_copied_when_handed_back.stdout
Commit: Text bytes bound by a let in an arm block and handed back owned are copied
Fixes: #3984
Reviewed: 75683b097f532030fb1dce109d71ac5373ab6b5b2b54437f7ffc0767ce173e16
Pushed: local 4ae084046edec7900f7e79b96841ebf1c3993d7e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
