Result: done
Files: scripts/drive.nika
Commit: The short checks' clippy gets as many compiles at once as the check for the mark
Body: cargo clippy --all-targets was red from the kernel's memory kill (dmesg: two clippy-drivers of 4.4 GB beside ledgers, unproved and perfgate in a cgroup of 13.4 GiB), not from a lint; drive_suite now sets CARGO_BUILD_JOBS from drive_check_builds (#5079).
Pushed: local d39c36c3ee02b3af0741cba0e30908025567fc10
Tests: cargo clippy -q --all-targets -- -D warnings alone on 7ea942b7 green (187 s); nikaia test drive_package and drive_merge_check green; pre-push green. No fails-before test: the memory kill is not reproduced in a test.
Gate: green
Deviation: the other red-free steps were not run again; no unpushed commit was at fault, the cause is in scripts/drive.nika; the clippy round under load was not repeated.
Found: none
Needs: none
Changelog: The driver's short checks run clippy with one compile for each 8 GB of memory, so the kernel no longer ends it beside the other steps.
Issue: complete
Friction: a driver already running was built from the old scripts/drive.nika, so its rerun of the checks has this fix only once it is restarted.
Disk freed: none (cache 3.4G, 7.6G free)
Reviewed: e30b52b1708d7f226e3f8d1442bf58d9e16daf59c1ed54450c191c6bf32adc9a
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
