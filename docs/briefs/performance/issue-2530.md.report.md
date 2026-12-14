Result: done
Files: benches/hello/bench.nika benches/hello/README.md
Commit: benches/hello: a warm run counted without its run record too, which shows what skipping check and lowering saves
Body: the skip itself was built before this run by "nikaia run: an unchanged file runs again from the record of its last run, not read or checked again" (#2421), with its test run_again_says_its_warning_once_and_reads_nothing (warning shown on every warm run); this commit adds row 2' (the run record removed, slot kept: the warm path before #2421) and re-measures the table at 12d353d1c: warm 50.3 M (nikaia 9.3 M) against 85.7 M without the record (nikaia 44.7 M), 35.4 M saved
Fixes: #2530
Tests: run_again_says_its_warning_once_and_reads_nothing passed (--both-settings); benches/hello/bench.nika ran green with NIKAIA=target/bins/12d353d1ca57/nikaia (every row byte-equal to Python's); pre-push green; no Rust and no tools .nika changed, so no build, clippy or lower-std
Gate: green
Deviation: no test added: the warning-on-warm-run test the issue asks for already exists from #2421 (run_again_says_its_warning_once_and_reads_nothing); the "drop" is shown as row 2' against row 2 in one table, since the earlier table (#860) was measured after the skip had already landed
Found: none
Needs: none
Changelog: Benchmarks: `benches/hello/` counts a warm `nikaia run` without its run record too: the record, which skips reading, checking and lowering an unchanged file, saves 35.4 M of nikaia's 44.7 M (warm run 1.25x Python's start instead of 2.13x)
Issue: wrong I7: the issue says the front end runs before the cache lookup on a warm run; since #2421 (4f2c15cf4, before #860's table) the run record skips it and the table #860 measured already showed it; rules-gap: an issue split from another should be checked against commits landed since the split (I-rule on duplicates)
Owner: none
Comment: #860 row 2' added to benches/hello: the warm run without its run record costs nikaia 44.7 M against 9.3 M with it (12d353d1c); scenario 4's nikaia rose to 268.8 M from the 156.7 M measured at c5c2c38a5
Friction: none
Disk freed: none (target/nikaia-project-tests 1.6G, disk 6.9G free; no new entry over 100 MB)
Reviewed: f4ca20e26bd04a8bd7ea158a2b5d39f2096966b4e8163888ef2b0bee036267c7
Pushed: local 0936fa1b30b1baf563c49ee9d223d978fb6b5be5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
