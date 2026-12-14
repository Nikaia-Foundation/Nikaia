Result: done
Files: crates/nikaia-std/src/compiler/emit_function.nika crates/nikaia-std/src/compiler/lowered/emit_function.rs tests/compiler/tests/a_struct_of_views_viewing_none_of_two_ref_parameters_is_static.nika tests/compiler/tests/a_struct_of_views_viewing_none_of_two_ref_parameters_is_static.stdout
Partial: crates/nikaia-std/src/compiler/lowered.rs
Commit: A struct result able to hold views that views none of several ref parameters is 'static, as a written view's is
Body: Traced: emit_function.nika `emit_function`, `nothing_borrowed` asked `holds_view(ty)` (views.nika), which sees only views written in the type (`ref String`, generics), so a struct result like `E` (views through its fields) was left elided: `fn opening(n: &N, ds: &[N]) -> E<'_, '_>` and rustc E0106, NK1343. It now also asks `carries_a_view`; the result-source inference (`rsrc_seed`/`buffered`) already covers such structs, so an empty `borrows` means the result views no parameter and `widens` writes `E<'static, 'static>`. Probe (issue's, whole) printed NK1343 "missing lifetime specifiers ... borrowed from `n` or `ds`" on HEAD b231109dd and prints `abc -` now; same for two `ref String` and two `ref N` parameters. The second lower-std moved no tools lowered file but emit_function.rs.
Fixes: #2836
Tests: new tests/compiler/tests/a_struct_of_views_viewing_none_of_two_ref_parameters_is_static ok --both-settings, failed on $NIKAIA_OLD (NK1343 rustc); --filter static 6 ok, borrow 6 ok, struct_of_views 4 ok, holds_view 1 ok, result_points 4 ok; lower-std fixpoint stable (md5 of lowered.rs/emit_function.rs equal after rebuild); pre-push green except lowered-digest (lowered.rs digest written by commit.nika)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a function with several `ref` parameters handing back a struct that may hold views, holding none, no longer fails in rustc with "missing lifetime specifiers"; its result is `'static`.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 3.6G, / 7.3G free, entries over 100 MB newer than the brief: yaml-facade/debug 1839 MB, rust-library-user/a39eb282 945 MB, possibly other agents)
Reviewed: 4766b6c5d336e7d7d0866be97c7b6eac6a954258b066bcabb74e3cb8003d9d3f
Pushed: local 7e55fa065f851e502bf642e295f0edca84dd4776
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
