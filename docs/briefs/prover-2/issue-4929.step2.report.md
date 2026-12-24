Result: done
Files: crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/an_element_pushed_into_a_list_of_views_is_lent.nika tests/compiler/tests/an_element_pushed_into_a_list_of_views_is_lent.stdout
Commit: An element read by its index and pushed into a list of views is lent (#4929)
Body: `out.push(all[i])` on a `Vec[ref Part]` was accepted by the checker and ended in NK1343 (rustc: expected `&Part`, found `Part`). `check_arguments` now lends an element as it lends a field (`out.push(arm.body)`, ADR-views-v5 D5). It blocked the seeds' fix that #4929 needs.
Part: #4929
Tests: the new program fails on the unfixed compiler with NK1343 and passes in both settings; the filters list_of_views 19, pushed 44, _view_ 221, index 88 pass
Gate: green
Changelog: An element of a list can be pushed into a list of views | `out.push(all[i])` on a `Vec[ref Part]` ended in an internal compiler error (NK1343); the element is now lent, as a field is.
Reviewed: b80da7e2db30af2bbdfa582690c6451f98f2c3984059b377702fca19cc71cc4b
Pushed: local d867fe95f5faee9d41b7fd414baa8c49c1a10791
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfjX7jVQscs2HX8FFK
