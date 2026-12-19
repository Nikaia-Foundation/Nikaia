Result: done
Files: crates/nikaia-std/src/compiler/check_fields.nika crates/nikaia-std/src/compiler/emit_core_places.nika crates/nikaia-std/src/compiler/keeps.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_fields.rs crates/nikaia-std/src/compiler/lowered/emit_core_places.rs crates/nikaia-std/src/compiler/lowered/keeps.rs tests/compiler/tests/safe_text_view_of_an_option_lends.nika tests/compiler/tests/safe_text_view_of_an_option_lends.stdout
Commit: `?.bytes` of a `String?` lends it and is typed `Bytes?`, positional or option
Body: keeps.nika classify: a SafeField `bytes`/`scalars`/`graphemes` of a parameter declared String/str keeps nothing, and named options now enter the body's declared types (the option form still kept); check_fields a_safe_field types `s?.bytes` of a text as `Bytes?` (it gave NK1245, masked by NK2105) and emit_core_safe_field writes `.as_ref().map(|it| it.as_bytes())`. One commit: both defects block the same program and share the test.
Fixes: #2911
Tests: new tests/compiler safe_text_view_of_an_option_lends both settings ok, fails on unfixed 439f580a8 with 3x NK2105 (counted, first_byte, option `label` of optioned); filters safe_field 3, option 84, bytes 45, keep 164 all ok both settings; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: `fn f(label: String?) -> i64 { return label?.scalars?.count() ?? 0 }` (same with `graphemes`) gives NK1245 "can't tell what type `label?.scalars` is" on HEAD; should run like `label.scalars.count()` (ADR-320 D11, ADR-279 D13); typing it `Seq?` in a_safe_field as for `bytes` then drew NK1343 (rustc: `count()` on `&Chars`, emitted `.as_ref().map(|it| it.chars()).as_ref()...Some(__nikaia_it.count())` with no `as i64`), suspected emit_core_places.nika emit_core_safe_method on a `Seq?` receiver
Needs: none
Changelog: `?.bytes` on a `String?` no longer keeps the text: `label?.bytes?.len() ?? 0` lends the option, positional or named, and has the type `Bytes?`
Issue: wrong I5: the expected program `label?.bytes.len() ?? 0` is NK1125 by ADR-279 D13 (no short-circuit), the right form is `label?.bytes?.len()`; it also missed that the checker gave NK1245 for `label?.bytes` once NK2105 was gone
Owner: none
Comment: none
Friction: none
Disk freed: none, cache 2.1G, disk 8.2G free, no new entry over 100 MB
Reviewed: e6a6f2a53ff10be4aaf04ca4f5a2e49d811b1c0a6e12066d075ee3aece237140
Pushed: local 023c4006150d0c84d2aea56fdf84a4a1e48a2f6c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
