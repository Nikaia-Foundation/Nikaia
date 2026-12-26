Result: done
Files: packages/logic/src/sv_simplex.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_simplex.rs
Commit: gomory_gmi keeps the cut in a map, its get falls back on sv_int(0) (#1302)
Body: 1dec5759 (step 1): check_core_ops_coalesce adds a fallback of the copy struct the left side holds to word_fallbacks, so `m.get(k) ?? zero()` is passed without `.into()` (rustc E0282 before); check_core_stmt no longer types `let known: R? = m.get(k)` over a copy struct as a map view, so `known ?? zero()` handed to a `ref R` gets its `&` (the comment's shape, rustc mismatched types before); this commit removes the parallel-Vec workaround in gomory_gmi.
Fixes: #1302
Tests: new tests/compiler/tests/a_coalesce_over_a_map_of_package_copies_falls_back_on_a_call ok --both-settings, FAILED on the unfixed binary (rustc refusal); --filter coalesce and fallback 29/29; nikaia test --project packages/logic 51/51; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `??` over a map of a struct that copies takes a call as its fallback: `m.get(k) ?? zero()` and `let known: R? = m.get(k); known ?? zero()` handed to a `ref R` compile (they failed in rustc).
Issue: complete
Friction: none
Disk freed: 0 (target/nikaia-project-tests absent; / 23G free of 252G, 43% used; no new cache entries over 100 MB)
Reviewed: 4c9bfd9d313249335a7e8e14fc252b1702aaffed7cbc386e64256ea531ceb326
Pushed: local d7c324c4d42aacebb0fd1a5dc3dbff4811f3abfb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
