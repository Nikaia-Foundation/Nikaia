Result: done
Files: scripts/drive.nika
Commit: drive: the short check runs the it suite with a 4 GiB cache limit
Body: project::a_second_project_links_the_std_the_first_one_built failed because the std entry of target/nikaia-project-tests, 1.9 GiB on its own, was evicted between its two builds under the 2 GiB the driver's environment sets; gate.nika already gives its full test runs 4G for that reason.
Pushed: local c94c879f627ca395c8ca9758b85d635b4a8a4f60
Tests: the failing test passes alone; drive_local_tests, drive_changed, drive_merge_check passed; pre-push green
Gate: green
Deviation: the whole it suite was not run again, so the eviction was not reproduced; the cause is read from the missing rlib and the entry's size
Found: none
Needs: none
Changelog: none
Issue: complete
Reviewed: 28cb9004c42c3601819a51841e790ec171b4243fff34f1d48e4b20f33d4bc2d4
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhePpfb767QBfML149Y
