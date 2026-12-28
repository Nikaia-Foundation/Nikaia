Close with a comment once the lane's commits are on develop (nothing to build):
* #5079: built by lane sat-search (report of 26.12., Fixes #5079), not ours; where drive_resume conflicts with our d53989e178 (#5320 = #5235), keep one of the two.
* #5865: only after the fix for #4630 (lane bugs, b5b3d477e3) is on develop; move it back in batch.txt until then.
* Next hand merge of develop (since 0.0.1857, #5717): wait for the fix of "a local that holds lists is dropped while a list of views into it is read" (comes as queue/27.12.priority.view-ends, or on develop; test a_list_given_views_out_of_a_holder_keeps_the_holder.nika; merge it in the same step). check_numbers4.nika: keep both insertions (open_item_answered; open_argument_parts..open_argument_params); open_part_typed = a_number_typed (develop), keep one, caller check_binds.nika:159. Lower with the older binary first.
* docs/briefs/focus.txt says `block 6` only while the hand merge above waits: delete the file once it is done.
- 0.0.1860: package session fixes literals_in (a shift's count) in check_numbers4.nika; at the hand merge take develop's version, do not fix in parallel
- #6051: when 0.0.1860 is merged, remove tests/compiler/tests/known/a_folds_written_running_type_is_kept.* if our test is in tests/
