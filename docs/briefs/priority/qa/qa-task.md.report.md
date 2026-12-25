Result: done
Files: crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/views.rs
Commit: A `catch` hands on a kept parameter whole, and an owned `Bytes` slot's index is guarded
Body: Two red short checks. (1) Merge interaction with develop's #4968 (44bc604c6d): a parameter a `catch` hands on is now kept, but `rsrc_passes_whole` (views.nika) did not list `catch` among the choices that hand a value on as it is, so a text moved into either text was refused NK2302 (`return cut(a) catch { other }` with `other: String`, no `Bytes` needed). It passes whole now, as `if` and `match` do. (2) `rsrc_an_owned_bytes_slot` (32026a9e8e) added an unproved index; it is guarded.
Part: #4968
Pushed: local ec52a7b256d127d3785ac032bb3497d8aaed8979
Tests: a_catch_that_copies_a_view_beside_made_text_hands_back_owned_text failed before, passes; tests/compiler filters catch, view, kept, keep, bytes, tether, parameters_place, subject, handed green at both settings; `it` keeps, result_source, stored_views, views_kept, tethers, views_handed_back, lending green; unproved --check current; lower-std fixpoint; clippy; pre-push green (expectations 1158)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a text parameter a `catch` handler hands on, `return cut(a) catch { other }`, is taken by value and handed back instead of being refused (NK2302).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none; test cache 4.5G, 30G free on /
Reviewed: cfbf0c654b5cb11643ff7df559701e8a1fac658e333b64fdc9f68f4948560147
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgfVHvTvK1rSAvcPZH
