Result: done
Files: benches/game/game.nika
Commit: game.nika: a failed callgrind run names its exit code and shows its own valgrind log
Body: The empty `callgrind of ... failed:` came from `must`, which prints only the run's stdout/stderr, while valgrind's stderr went to `out/valgrind.log`, one file shared by every binary (and by any other game.nika run in the same target/game-bench). That is why the log the run read was another binary's (rust-x86-64-on). `count` now writes `out/<binary's path under work>.callgrind.out` and `.valgrind.log`, and on failure prints the exit code and the last 20 lines of that log. `must` also prints the exit code. Rerunning `json-large.x86-64-v3.off` under callgrind today works (exit 0, 1,376,758,442 Ir). `brk segment overflow` shows up in every successful run too: it is a valgrind warning, not the cause. So the #2071 failure was most likely a concurrent game.nika run sharing target/game-bench/out; the cause is not settled.
Fixes: #2359
Tests: `game.nika -- json-small` run twice, green with per-binary logs (serde_json 490.2, Nikaia 595.0 Ir/byte off, 1.21x); the same run with a stand-in valgrind that exits 3 prints `callgrind of .../rust-x86-64-on/release/json failed (exit 3); the end of .../out/rust-x86-64-on-release-json.valgrind.log:` and its line; nikaia check and fmt --check clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none; nikaia-project-tests 2.1G, disk 9.1G free (77 % used)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 2b7fff323366711dbd00cb1d0d7b140f988af78bac0e8f9a4c2f666f401ff687
Pushed: local d8967747a5e5eda15a9417b41f7a5ddce98669f6
