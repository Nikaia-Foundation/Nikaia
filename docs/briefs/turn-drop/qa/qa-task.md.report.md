Result: done
Files: scripts/perfgate.nika tests/compiler/tests/perfgate_run_environment.nika tests/compiler/tests/perfgate_run_environment.stdout
Commit: perfgate: a run row counts its program with PATH alone in its environment
Body: The red brc.nikaia row (+1.06 % over 1 %) was not the batch's: the Rust the compiler emits for brc is the same before and after the unpushed emit commits, and the count moves with the size of the caller's environment (16.31M in a session with 12.5 KB of variables, 16.15M under env -i; __tunables_init 139k). A run row's command now runs under env -i with PATH; no baseline line changed. brc also stands about 0.8 % over its line in this environment with rustc 1.97.0 and the std of origin/develop, so the margin left is small.
Pushed: local 924bd7484206bb49847565bd6d578fe390259ee4
Tests: tests/compiler --filter perfgate 3 passed, --filter drive_perf 1 passed; perfgate_run_environment fails with the old script (output differs, Perf: red); perfgate --only brc.nikaia,check.gate,check.chain green: brc 16192654 (+0.45 %), check.gate -3.13 %, check.chain -2.17 %; pre-push green; no Rust changed
Gate: green
Deviation: installed rustc 1.97.0 to compare the toolchains and removed it afterwards
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the toolchain went from rustc 1.97.0 to 1.100.1 on 2026-12-22 (about 0.25 % on brc with the same source), which leaves brc.nikaia close to its 1 % line
Disk freed: own scratch directory /tmp/qa-turn and the 1.97.0 toolchain
Reviewed: f21ba280d33abf71648b5362c76a84176cbdaa822ef1027494c754ffedf52147
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgw7tLqSj3m1jytJAh
