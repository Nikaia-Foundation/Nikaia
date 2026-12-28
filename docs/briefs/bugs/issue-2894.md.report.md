Result: done
Files: crates/nikaia-std/src/compiler/emit_function.nika crates/nikaia-std/src/compiler/ledger_items.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_function.rs crates/nikaia-std/src/compiler/lowered/ledger_items.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_struct_of_views_viewing_none_of_two_ref_parameters_is_static.nika tests/compiler/tests/a_struct_of_views_viewing_none_of_two_ref_parameters_is_static.stdout
Commit: A struct holding another file's view-carrying type is tethered, and a struct result viewing none of several ref parameters is 'static
Body: Traced: ledger_items.nika `declare_items` read a struct's `tethered` (and an enum's) against `borrowing[u]`, the types unit u itself declares, so `struct Line { first: Tok }` with `enum Tok { Word(ref String) }` in another file got no `tethered`; views.nika `package_borrowing_types` then did not count Line, `rsrc_seed`/`rsrc_function` skipped the function (not `buffered`), its ledger `borrows` stayed empty, and 7e55fa06's `nothing_borrowed` wrote it 'static. `declare_items` now reads against the union of every unit's set. Two-file probe (enum Tok in tok.nika, `fn first_of(text: ref String) -> Line { return Line { first: Tok::Word(text), count: 1 } }`) had no `tethered` on Line and no `returns` on first_of before; now `tethered = ["first"]`, `returns = "first: ref(text)"`, as the one-file twin. Re-applies 7e55fa06 (`holds_view(ty) || self.carries_a_view(world, ty)` in emit_function `nothing_borrowed`) and its test. Second lower-std moved no lowered file.
Fixes: #2894
Pushed: local 5d52e0e922e42576af1e3471cb54b53b9b6acf5e
Tests: a_struct_of_views_viewing_none_of_two_ref_parameters_is_static ok both settings, fails on $NIKAIA_OLD (NK1343); tests/language 404/404 (views_across_files); --filter static 6/6, borrow 8/8, struct_of_views 4/4 (both settings); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a function with several `ref` parameters handing back a struct that may hold views, holding none, no longer fails in rustc with "missing lifetime specifiers"; its result is `'static`. A struct whose field is a view-carrying type declared in another file of the package is now recorded as holding a view in the ledger.
Issue: wrong I7: the result-source inference does follow a view into a variant's payload; the function was never walked, because the ledger wrote no `tethered` for a struct whose field type is a view-carrying enum of another file (ledger_items.nika `declare_items`)
Friction: none
Disk freed: none (target/nikaia-project-tests 1.4G, / 9.7G free)
Reviewed: a8ad6c782e01ac86c04ea875504366daff631dd21e5b73fd12b628a7b769287f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
