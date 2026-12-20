Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_actions.nika tests/compiler/tests/drive_cleanup.nika tests/compiler/tests/drive_improve_plan.nika tests/compiler/tests/drive_issue_check.nika tests/compiler/tests/drive_proved.nika tests/compiler/tests/drive_queue_waits.nika tests/compiler/tests/drive_rejected_push.nika tests/compiler/tests/drive_run_body.nika tests/compiler/tests/drive_time_up.nika tests/compiler/tests/drive_wake.nika tests/compiler/tests/drive_wip.nika tests/compiler/tests/focus_rotation.nika tests/compiler/tests/found_collected.nika 
Commit: drive.nika: a test hook's directory and second file are read under the checkout
Body: drive_read, drive_append, drive_briefs_gone and the hook helpers (report_of, unrun, last_report, report_aside, proved, pickup, waiter_state, ci_wait, run_record) open every name under fs::Root::Dir(".") instead of Anywhere, so a name that leaves the checkout throws at the root (ADR-raw-sinks-1 D11). The 13 tests that passed scratch paths with cwd = repo now make a lane target/drive-test/<test>/<scratch id>, pass relative names and remove the lane at the end. check scripts/drive.nika: NK1308 328 -> 90, none at the hook dispatch.
Fixes: #2577
Pushed: local 6b89aa5ae5aec69e191a045880eb0c0891c20d7a
Tests: nikaia test --both-settings --project tests/compiler --filter drive 29/29, focus_rotation 1/1, found_collected 1/1; the old tests against the new drive.nika failed 9 of 29 (scratch paths throw "the name leaves the root"); --report-aside on a scratchpad dir now exits 1 with that error
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: drive.nika reads a test hook's directory and second file under the checkout (fs::Root::Dir("."), ADR-raw-sinks-1 D11); its tests pass lanes under target/drive-test/
Issue: meets I1-I13; complete
Owner: none
Comment: #2470 drive_read, drive_append and the hook helpers are under fs::Root::Dir(".") since the fix for #2577; 90 NK1308 remain in the production loop (drive_settle, drive_suite, drive_stop, drive_builder, drive_queue, lock and focus.txt writes, drive_issue_check's mktemp)
Friction: none
Disk freed: none (cache 1.6G, / 6.6G free; entries over 100 MB newer than the brief: rust-library-splice/ae44960b 841 MB, rust-library-user/ae44960b 757 MB, not from the drive tests)
Reviewed: c8ee40ce3575ef52fd2d433dd81815125e7971dcbab9acf31a9cb09d200df48e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
