Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_package.nika tests/compiler/tests/drive_package.stdout
Commit: The check before a push gives clippy a number of compiles, so it is not ended for memory
Body: The red step was no lint: the memory cgroup (14 GB) ended clippy-driver (signal 9) while clippy's two compiles of nikaia-compiler, 4.5 GB each, ran beside the other checks. drive_watch_tests now passes `-j drive_check_builds(..)` as the mark check already does (#5079). None of the unpushed commits caused it.
Pushed: local 97942d8ec4bda54eb1c67b6c2636ce478345e5f8
Tests: cargo clippy --all-targets -- -D warnings alone green (1m 47s); drive_package, drive_package_integrate, drive_merge_check green; new drive_package line counts the old command 0 times by its pattern (not run against the old script)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the same clippy OOM had already cost an earlier QA run today; qa-input.txt buries "signal: 9" under two rustc command lines of many kilobytes; crates/nikaia-compiler/src/emit_below.nika and emit_grammar.nika are modified and uncommitted in the checkout (not QA's, left alone)
Disk freed: none (test cache 3.4G, 17G free)
Reviewed: 695f527a281cb3c5625e34b1145edfcf1350aac5df0130a2ee26bfb8512f6f89
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
