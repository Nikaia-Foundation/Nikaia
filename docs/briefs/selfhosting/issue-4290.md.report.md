Result: done
Files: crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_core_places.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/emit_core_places.rs tests/compiler/tests/view_field_takes_owned_nullable.nika tests/compiler/tests/view_field_takes_owned_nullable.stdout
Commit: A ref T? field takes a T? of its own read off a place, lent inside its option
Body: check_core_places_a_declared_field now accepts a `T?` of its own into a `ref T?` field where the value is a local or a field/element read off a place (the same places a `ref T` field lends), records it in lent_fields (so view_changes sees the view) and in the new fact `opened_fields` (value -> `.as_deref()` for String, Bytes, fs::Path, `.as_ref()` otherwise, check_core_places_opening); the struct-literal emitter writes `(value).as_deref()` in place of `&value`. Covers text, Bytes and a struct, off a lent parameter's field and off a local.
Fixes: #4290
Tests: new view_field_takes_owned_nullable both settings green, failed on $NIKAIA_OLD (NK1106 on `V.text`); issue probe prints `a`; `nikaia test --filter field` 301/302, the one red a_moving_field_taken_out_of_a_parameter_still_keeps_it fails on $NIKAIA_OLD too (red on develop, not mine); pre-push green except its expectations step, whose two reds (that one and let_moved_read_again) fail on $NIKAIA_OLD as well; lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `ref T?` field takes a `T?` of its own read off a place (`V { p: o.p }`), lent inside its option as a `ref T` field takes a `T` (Part I 2.3, #4290).
Issue: complete
Friction: `nikaia fmt` of check_core_places.nika rewrites ~40 pre-#2976 `if` heads (#4100); the hunk had to be re-laid by hand to commit only its own lines.
Disk freed: none (cache 2.2G, disk 29G free, no new entry over 100 MB)
Reviewed: d44c61cef06b346b53802635218cb13f1bf8710127ca5fd2fab2947ae4c2c3bc
Pushed: local a101ffc4e33de06694a93c24aec5698b6e9e0dbc
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
