Result: partial: step 1 (the leaf helpers under Dir(".")) and step 4 (rev-parse sites) are not built: a decision is needed first, see Needs
Files: scripts/drive.nika
Commit: drive.nika: temporary files under fs::scratch(), directory listings under root.join(dir) (ADR-raw-sinks-1 D12, D13)
Body: the five mktemp sites outside drive_issue_check (drive_merge_regenerate, drive_badges_check, drive_badges_once, drive_comment, drive_issue_new) are fs::scratch(); the gh bodies are written as body.md under it and passed as f"body=@{s.path().to_text()}/body.md"; the five read_dir sites list "." under drive_here().join(dir) (drive_here() = fs::Root::Dir(".")) and open each name under that root; drive_sweep lists under Dir(TMPDIR) and asks Dir("/proc") for the pid; drive_silence_stop_hook opens its hook under Dir(HOME). NK1308 in `nikaia check scripts/drive.nika`: 323 before, 312 after; none left at a read_dir, mktemp or TMPDIR site; 8 remain where drive_pickup's listed names, as `{dir}/{stem}`, reach drive_report_of, drive_read and drive_builder_after (step 1 and the lane helpers). Step 1 was built and run (323 to 26 warnings) and backed out: 17 of drive's 28 tests failed with "the name leaves the root it was given".
Part: #2470
Tests: `nikaia test --filter drive` in tests/compiler (28 programs): 28 passed; pre-push green; the Dir(".") version of step 1 failed 17 of them (drive_actions, drive_changed, drive_cleanup, drive_docs, drive_improve_plan, drive_issue_check, drive_named_filters, drive_post_body, drive_proved, drive_queue_waits, drive_rejected_push, drive_relower, drive_run_body, drive_scripts_only, drive_time_up, drive_wake, drive_wip), and drive_named_filters passes with HEAD's drive.nika from a git archive copy
Gate: green
Deviation: steps 1 and 4 not built; drive_pickup's read_dir now lists under drive_here().join(dir), so a lane directory outside the checkout would throw there (every lane directory today is relative, docs/briefs/<lane>)
Found: none
Needs: supervisor decision: drive's test hooks take files and directories outside the checkout as CLI arguments (tests/compiler/tests/drive_named_filters.nika runs `drive.nika -- --named-filters {tmp.path().to_text()}/drive` with cwd = the repo; under fs::Root::Dir(".") drive_read throws `Error: the name leaves the root it was given: /root/.cache/nikaia/test-places/.../nikaia-scratch-.../report.md`; a CLI argument is outside, so `fs::read_to_string(a[1], fs::Root::Anywhere)` is NK1308), so the helpers cannot move to Dir(".") until it is decided how a hook receives its files: on stdin as #2466 does for drive_issue_check, under a root the test hands over (cwd = the test's scratch with the repo as an argument), or read under Anywhere at the dispatch in main with the warning kept there; no decision yet
Changelog: drive.nika makes its temporary directories with fs::scratch() instead of mktemp and opens the names it lists under root.join(dir), so no NK1308 is left at a read_dir or mktemp site outside drive_issue_check.
Issue: wrong I7: "drive runs from the repo root, so repo paths work" holds for the driver, but 17 of drive's tests hand its hooks files and directories in fs::scratch() outside the checkout, so step 1 under Dir(".") breaks step 5; wrong I8a: the issue counts 14 read_dir sites, drive.nika has 5; broke I4b: step 2's form f"{s.path()}/name" (also in ADR-raw-sinks-1 D12) is NK1201 in a text f-string (the NK1201 row refuses an fs::Path hole), it needs s.path().to_text(); broke I11: "the lane-directory helpers (drive_settle, drive_builder, ...)" leaves the set open, while drive_report_aside and drive_proved, named in step 1, take a lane dir too
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.3G, / 14G free, no new cache entry over 100 MB)
Reviewed: 52caccdfb45da4ae31d1ff67b6e2c7e4e26b9256860a72b6d0a1b6c965f71017
Pushed: local 3d1a28aaafbcab4eeb44144d265f58d4d4e4153f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Needs: #2466
