Result: done
Files: crates/nikaia/src/parser/mod.rs crates/nikaia-std/src/compiler/ast.nika crates/nikaia-std/src/compiler/check_attributes.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_grammar.nika crates/nikaia-std/src/compiler/comptime_tree.nika crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/grammar_types.nika crates/nikaia-std/src/compiler/node_numbers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/ast.rs crates/nikaia-std/src/compiler/lowered/check_attributes.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_grammar.rs crates/nikaia-std/src/compiler/lowered/comptime_tree.rs crates/nikaia-std/src/compiler/lowered/emit_grammar.rs crates/nikaia-std/src/compiler/lowered/grammar_types.rs crates/nikaia-std/src/compiler/lowered/node_numbers.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/grammar_members_wire_names.nika tests/compiler/tests/grammar_members_wire_names.stdout tests/compiler/tests/grammar_members_two_wire_names.nika tests/compiler/tests/grammar_members_two_wire_names.stderr tests/compiler/tests/grammar_members_a_field_never_read.nika tests/compiler/tests/grammar_members_a_field_never_read.stderr tests/compiler/tests/an_attribute_with_no_fields.nika tests/compiler/tests/an_attribute_with_no_fields.stdout
Commit: members name: reads each field by a build-time wire name (ADR-grammar-typed-read-v2 D4)
Body: Parser takes `name: f` in `members[T](..)` and stores it as `Pattern::Members.on_name`; the checker runs `f` over every field in one sub-program (a new every-field `TURN_MARK` turn in comptime_tree.nika) and keeps the names in `facts.member_names`; the emitter matches keys against them, a field named null is never matched and takes its default or null; NK1311 (two fields, one wire name) and NK1312 (a field left unread with no default and not a T?) refuse at the call. Also fixed in check_attributes.nika: a `@meta::Attribute` struct with no fields (`pub struct Skip {}`, ADR D4's example) was NK1135 "no struct called Skip", because `fields_of` is null for an empty struct; tested by an_attribute_with_no_fields. Rust added (for #557 / #125): parser/mod.rs `enum MembersOption` and the `name` alternative of `g_members_option` (the grammar parser block is Rust).
Fixes: #3136
Tests: new grammar_members_wire_names, grammar_members_two_wire_names (NK1311), grammar_members_a_field_never_read (NK1312), an_attribute_with_no_fields: each failed on the unfixed compiler ($NIKAIA_OLD: parse error at name:, resp. NK1135), green --both-settings; filters grammar_members 11/11, field 235/235, turn 82/82 green; issue probe prints `1 2`; clippy, cargo fmt, lower-std fixpoint, pre-push green
Gate: green
Deviation: the empty-attribute fix is in the same commit as #3136, not its own, since both commits would share lowered.rs and nikaia.proofs
Found: none
Needs: none
Changelog: Grammars: `members[T](..; name: f)` reads each field under the name the build-time function `f(meta::Field) -> String?` gives it; a field named `null` is not read; NK1311 refuses two fields with one name, NK1312 a field left unread with no default that is not a `T?`. A `@meta::Attribute` struct may have no fields.
Issue: meets I1-I13; the probe and the expected output were exact
Owner: none
Comment: #2602 members `name:` is built (#3136); item 4 (toml dashed keys) can use `name: toml_name` now
Friction: `nikaia test --bless` does not write a missing .stderr for a refusing test program (both grammar_members_two_wire_names and grammar_members_a_field_never_read stayed without one), so I wrote them from the failure output by hand; scripts/probe.nika --file refuses a scratch path outside the checkout
Disk freed: none; target/nikaia-project-tests 2.4G, / 4.7G free; no new cache entry over 100 MB
Reviewed: b6f29aa25b98458df6143d0eb9f7d391a5932d3db8e06f47dec779ec6397b19c
Pushed: local 747090f3f56baab4d80b044abcb091c8dd2f47b9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
