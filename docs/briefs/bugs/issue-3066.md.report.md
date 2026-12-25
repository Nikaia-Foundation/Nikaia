Result: done
Files: crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/buffers.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_map_that_drops_entries_takes_owned_text_beside_views.nika tests/compiler/tests/a_map_that_drops_entries_takes_owned_text_beside_views.stdout
Commit: A keeper that drops entries holds one buffer at a time only where every text put into it is held
Body: buffers.nika `decide_source` chose `KeepAt::Element` for a keeper that sheds across a loop, but `held_one_per_buffer` holds only the puts that view this source; owned text, a literal or a parameter view put at the same position stayed bare, and an `EitherText` element type was never made `Held` (NK1343). The new `all_held` keeps the per-buffer keep only where every put at a position this source reaches comes from a buffer source of the frame; otherwise the frame keep, as before #2858. emit_core_calls.nika: `keys[0].into_either()` emitted `(*get(&keys, 0)).into_either()`, a move out of a borrow (NK1343 on HEAD even without a loop, `m.insert(keys[0], 1)` into a mixed map); a list read now lends its `&T` (`IntoEither for &String` / `&&str`).
Fixes: #3066
Pushed: local b613d653efbc0a1fd03cefb81ab5d8e612d4da9d
Tests: new tests/compiler/tests/a_map_that_drops_entries_takes_owned_text_beside_views (owned/literal/param-view/map-value shapes) failed on the unfixed binary 5292d6a3f (NK1343 x3: Expected `EitherText`, found `Held`) and passes --both-settings; a_map_overwritten_by_key_frees_the_buffer_it_replaced, a_swap_remove_frees_the_buffer_it_takes, a_list_that_drops_views_counts_once_per_buffer, a_field_overwritten_in_a_list_frees_the_buffer_it_replaced, filters either (24), held/keep/drops/index green --both-settings; lower-std fixpoint held; issue probe prints 4
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a map that drops entries in a loop accepts owned text, a literal or a parameter's text beside views of a local buffer (it lowered to Rust that refused it), and an indexed text read handed to a mixed collection is lent, not moved (#3066).
Issue: wrong I7: the cause is not the keep plan's `decide` / emit_stmt's kept put but buffers.nika `decide_source` choosing `KeepAt::Element` while `held_one_per_buffer` holds only this source's puts (checked: `Vec.push` gets the frame keep and passes, a map of only views gets `Held` and passes, adding any unheld text put fails)
Owner: none
Comment: none
Friction: `nikaia fmt` re-indented the whole `else if` chain one level when its condition wrapped (`} else if a && b && all_held(id.clone(),` split over lines); a `let` before the chain avoided it; a parameter `id: ref (i64, String)` is refused by the parser ("Expected identifier here, but found `(`"), by-value used as held_one_per_buffer does
Disk freed: none (cache 2.7G, 7.8G free on /; no new cache entry over 100 MB)
Reviewed: 4fe592b0204fde069efd8219f0fd0120b0d81d1821b8487141f4678899174df1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
