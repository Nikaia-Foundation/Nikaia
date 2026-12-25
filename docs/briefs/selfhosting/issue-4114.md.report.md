Result: done
Files: crates/nikaia-compiler/src/describe.nika crates/nikaia-compiler/src/emit_item.nika crates/nikaia-compiler/src/ledger.nika crates/nikaia-compiler/src/ledger_ops.nika crates/nikaia-compiler/src/ledger_text.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/describe.rs crates/nikaia-compiler/src/lowered/emit_item.rs crates/nikaia-compiler/src/lowered/ledger.rs crates/nikaia-compiler/src/lowered/ledger_ops.rs crates/nikaia-compiler/src/lowered/ledger_text.rs crates/nikaia-compiler/src/lowered/signature.rs crates/nikaia-compiler/src/lowered/surface.rs crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/signature.nika crates/nikaia-compiler/src/surface.nika crates/nikaia-compiler/src/ty.nika crates/nikaia/src/project.rs tests/compiler/tests/describe_drafts_an_opaque_trait_method.nika tests/compiler/tests/describe_drafts_an_opaque_trait_method.stdout tests/compiler/tests/a_described_rust_trait_has_an_associated_type.nika tests/compiler/tests/a_described_rust_trait_has_an_associated_type.stdout tests/compiler/tests/a_rust_trait_impl_leaves_out_an_associated_type.nika tests/compiler/tests/a_rust_trait_impl_leaves_out_an_associated_type.stdout tests/compiler/tests/describe_drafts_an_associated_type.nika tests/compiler/tests/describe_drafts_an_associated_type.stdout 
Commit: A described Rust trait carries associated types (ADR-associated-types-v1 D6)
Body: Descriptions' trait_types, rust_types and impl types reach the checker: Rust foreign_library's merge loops moved into ledger_ops.nika described_into (net Rust removed, project.rs is now one call). The ledger reads/writes a trait's rust_types = ["Name: Rust bound"]. An impl of a described trait finds its types in self.described and lowers type Item = i64; inside impl ::shapes::Source. describe drafts types, rust_types, a method's Self::Item as Self.Item and an [impl] record's fixed types; a generic, defaulted or where'd one is a note (§6). Fixed in the area: ledger.nika variables() declared the Self of a projection Self.Item as a type variable, so a draft read [Self](ref self) -> Self.Item and the check failed NK1245.
Fixes: #4114
Tests: three new tests pass on both settings and fail on the old binary f6016c8d0 (NK1396 fixes Item which Source doesn't declare, plus NK1402, and lower exit 1); the describe_drafts, rust_trait, associated, ledger and described filters pass on both settings; describe_drafts_an_opaque_trait_method was re-blessed, as intended: types = ["Unit"] in place of the old note; it describe:: ledger:: 23 ok; nikaia --lib project:: 10 ok; clippy clean; pre-push green, expectations green (953); lower-std fixpoint holds
Gate: green
Deviation: one commit for the three items; their files (ledger.nika, describe.nika) interleave, so the Fixes commit carries item 3 together with items 1 and 2
Found: none
Needs: none
Changelog: A described Rust trait carries associated types: a contracts trait table's types (and rust_types for a Rust bound) reach the checker, a Nikaia impl fixes them and lowers to type Item = T; inside the Rust impl, and nikaia describe drafts them along with the fixed types of the crate's own impls (ADR-associated-types-v1 D6).
Issue: met I1-I13; the prompt listed #4107, #4108 and #4113 as open, but their fixes (ae83129f5, 09207b56a, c52abad97) are ancestors of HEAD, as the supervisor's comment says, so I proceeded
Owner: none
Comment: #4114 The fixed types of a recorded [impl] are drafted and absorbed, but a call through a bound met by a Rust impl only uses them once D5 (the bound met by a Rust impl) is built: check_calls impl_fixed_types looks them up under the short key.
Friction: the first build after adding a .nika pub fn that project.rs calls fails until lower-std writes the lowered fn: I commented out the call for one cycle; nikaia fmt reindented signature.nika sends(), not mine (#4100), which I put back by hand
Disk freed: none (cache 1.1G, / 43G free; new entry over 100 MB: rlib/af187e66 386 MB)
Reviewed: 3853d83460f41969d0aecc7540b3e702ebcb7ce65ad7b4657bbc0d866521e6a2
Pushed: local 6e08cb1d66b4ccf1c795431ff7c322583a627253
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
