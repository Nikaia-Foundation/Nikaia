Result: blocked
Files: none
Commit: none
Pushed: none
Tests: none (blocked before any edit; dependency #3376 open)
Gate: green
Deviation: none
Found: none
Needs: #3376 (winnow-grammar fold_loop! carries the item's lane): the 6-instruction spill at 0x50(%rsp) is SROA lane item.sroa.23 of Result<Reading, ErrMode<ParseError>> in winnow-grammar's fold_loop!, settled on 7523db55a (comment on #3350), so the fix lies there, not in emit_fold.nika or map.rs
Changelog: none
Issue: wrong I7: the suspected cause (Reading.temp kept for the vacant path of entry().or_insert_with) was shown false by the earlier run's settling check; the slot is winnow-grammar's Result niche lane, so items 2 and 3 wait for #3376
Owner: none
Comment: none
Friction: none
Disk freed: none (nothing built; target/nikaia-project-tests untouched)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #3376
