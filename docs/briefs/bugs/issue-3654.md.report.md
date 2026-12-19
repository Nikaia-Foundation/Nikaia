Result: done
Files: crates/nikaia-compiler/src/emit_core_places.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_places.rs tests/compiler/tests/null_repeat_no_clone.nika tests/compiler/tests/null_repeat_no_clone.stdout
Commit: [null; n] of a T? fills with absent values and clones nothing
Body: emit_core_list_repeat lowers a repeated `null` as `List::from_iter_in(repeat_with(|| None).take(n), Outside)` for a list and `[const { None }; _]` for an array, so `T?` of a generic or non-clone `T` compiles; the array twin (`Array[K?, 3] = [null; 3]`, rustc `K: Copy`) had the same defect and is fixed with it.
Fixes: #3654
Pushed: local fbadb6389e35dc01d46ffba636672622662c729a
Tests: new tests/compiler/tests/null_repeat_no_clone (list, array, generic and direct, NoClone struct) ok with --both-settings; on $NIKAIA_OLD it fails with NK1343 `Option<K>: Clone` and `K: Copy`; pre-push green (expectations 966 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: `[null; n]` of an optional type no longer needs its type to clone (a list) or copy (an array).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: 8396633ab4af014b9bd94d0cbfcf036026cc378aead839d976e8e310beb76351
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
