Result: done
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/text_tiers.rs tests/compiler/src/fields_beside.nika tests/compiler/src/fields_beside_caller.nika tests/compiler/tests/views_fields_of_a_type_beside.nika tests/compiler/tests/views_fields_of_a_type_beside.stdout tests/compiler/nikaia.contracts tests/compiler/nikaia.derived tests/compiler/nikaia.lock tests/compiler/nikaia.proofs
Commit: Text tiers read the fields of a type declared in another file of the package
Body: A `String` field (or a list of them) of a struct declared beside, read through a lent parameter, is a view of it, and a `from self` method of a type beside hands back a view of its lent receiver: `w.key`, `w.names[0]` and `w.words.resolve(id)` drew NK1131/NK1104 when the types lived in another file (#585 item 2). The beside maps gain `views` (Rust plumbing in crates/nikaia/src/text_tiers.rs, for #557/#125).
Part: #585
Changelog: Fixed: a field of a type declared in another file, read through a lent parameter, is handed back as a view (#585).
Reviewed: c43aa6d35a762da9a8627da5b76ec6ad0d7e88f6e251399f4207737c931469a4
Pushed: local 60bb89422cbc92b25ce4585d49dd3f01063a7ced
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
