Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_list_of_views_is_bound_again_after_a_local_whose_field_it_views.nika tests/compiler/tests/a_list_of_views_is_bound_again_after_a_local_whose_field_it_views.stdout
Commit: views: a list of views is bound again after a later local whose field holds what it views (ADR-views-v4 D5)
Body: check_core_ty_names now walks the fields of a type the checker knows (fields_of, recursive types guarded), not views and not for text lists (which the frame's keep serves): `let mut out: Vec[ref Tree] = []; let extra = mk(4); out.push(first(extra))` with `struct Arm { body: Tree }` gave rustc NK1343 "`extra` does not live long enough"; the list is now rebound after `extra`. Part of the fix for #3306.
Part: #3306
Changelog: Views: a list of views declared before a local whose field holds what it views (a `Vec[ref Tree]` and an `Arm { body: Tree }`) no longer fails in Rust with NK1343 (#3306)
Reviewed: 7c5df8e32b0cd8684adcb771c0e90863cf2ef02f2420cde8bd59edbf0fcb9ede
Pushed: local 92db27946a114ff53d41b81519e251c2b4e64300
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
