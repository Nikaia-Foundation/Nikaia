Result: done
Files: crates/nikaia-compiler/src/check_patterns.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_patterns.rs tests/compiler/tests/a_pattern_over_a_module_s_struct_types_its_fields.nika tests/compiler/tests/a_pattern_over_a_module_s_struct_types_its_fields.stdout
Commit: a pattern over a struct of a module or package types the fields it binds
Body: `match e { db::NotIdentifier { part } => part.bytes.len() }` drew NK1343 (rustc: field `bytes` of struct `String` is private): the checker's pattern_parts looked a struct pattern's fields up among the file's own structs only, so `part` had no type and `.bytes` was lowered as a field. It now asks fields_of, as `e.part` does (Part I 3.4, ADR-291 D10). a_struct_pattern_that_leaves_fields_out reads the same fields, so a module's struct pattern that leaves fields out without `..` is NK1234 instead of a rustc error.
Part: #4035
Changelog: A pattern over a struct of a module or a package (`db::NotIdentifier { part }`) gives each field it binds the field's type, and one that leaves fields out without `..` is NK1234 (both were rustc errors, NK1343)
Gate: green
Reviewed: b3056ed24ac948ea99350f89298dca0f8058f82fbbb7de2d1e7c89cc16b5acea
Pushed: local d2ca5c942679b3ab9f095166021091757ad61934
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
