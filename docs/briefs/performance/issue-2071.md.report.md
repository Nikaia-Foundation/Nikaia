Result: done
Files: packages/json/src/main.nika packages/json/nikaia.contracts packages/json/nikaia.derived packages/json/nikaia.lock packages/json/nikaia.proofs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/json/lowered.rs crates/nikaia-std/src/compiler/lowered/json/lowered/main.rs
Commit: json builds a value's path only when reading fails
Body: `value` no longer takes a `path` and formats `f"{path}[{at}]"` / `f"{path}.{key}"` per element; `fail` leaves the path empty and each `value` a failure leaves puts its step in front in a `catch` (`within`), `parse` the `$`. Cause checked (I7): callgrind of the json-large bench binary (x86-64, overflow checks off, stdin target/game-bench/out/json-large.input) before 2,268,707,448 Ir with task_block::text::format 727,510,842 (32 %), after 1,383,840,490 Ir (-39 %) with no text::format; output md5 4bfb653c... identical.
Fixes: #2071
Pushed: local 37bfb72c53d343746e000c4b45b6b470637fb117
Tests: json package `nikaia test --project packages/json` 9/9 (errors_carry_position_and_path pins every path shape: `$`, `$[2]`, `$.a`, `$.a[2]`, `$.a.b[2].c`, `expected :` at a key); lower-std fixpoint stable; pre-push green; `game.nika -- json` stopped at callgrind of json-large.x86-64-v3.off (valgrind brk segment overflow, environment), so the figures above are a direct callgrind
Gate: green
Deviation: no tests/compiler/tests test failing before: the change keeps every output the same and only drops instructions; the existing package test errors_carry_position_and_path pins the paths, and the count is the probe (2,268.7 M to 1,383.8 M Ir)
Found: none
Needs: none
Changelog: json: reading no longer builds the path text of every value; it is made only when reading fails (json-large -39 % instructions)
Issue: broke I5: the Found names no expected figure from a reference run, only "about 1.27x", while the property that holds is "no text formatting on a successful read"
Friction: `nikaia run benches/game/game.nika -- json` fails with an empty message `callgrind of target/game-bench/bin/json-large.x86-64-v3.off failed:` and leaves valgrind.log of another run (rust-x86-64-on, `brk segment overflow`), so the bench's own table could not be had
Disk freed: scratch before-build target; nikaia-project-tests 2.1G, disk 4.3G free (89 %)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 3a61c8a21a6c2b3707baf900e100ba9d56c80a3d8b488d7e6af6cf3bb07ea314
Supervisor: 2026-11-19: auto-accepted (Result/Deviation as written)
