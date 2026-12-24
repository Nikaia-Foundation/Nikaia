Result: done
Files: crates/nikaia-compiler/src/check_core_comptime.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_comptime.rs
Commit: A build-time callee the rule forbids stays NK1152, not NK2605
Body: cb27ab12fe refused a failing comptime or default with NK2605 before the build's rule was asked, so a callee that prints or pauses (and also throws) lost its NK1152: 4 `it` tests red. NK2605 is now left out where a callee is forbidden by bt_may_not_run, read with comptime_culprit; a `catch` would not let such a call run. The new package-grammar helper also added two unproved index sites (the unproved ledger grew, 978 to 980); it reads them with `get` now.
Pushed: local bde8214d21990136934612f9ace3122639bacbe1
Tests: cargo test it attributes:: build_time:: comptime_compiled:: 85 passed; nikaia test --filter comptime 53, build_time 12, default 19 passed; unproved --check current; clippy and pre-push green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 5841dac5bfecd8b441f4569e1b9d386fd79fd79f9e8c9ac07f14ab98d0980a59
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
