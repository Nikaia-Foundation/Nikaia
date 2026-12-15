Result: partial; items left: 4 (the run-time check under warn, which D7 has not built for D18: #2694) and the rest of 6 (25 NK1308 warnings in scripts/ that the old "--" proved: agent.nika 540-655, commit.nika 154-484, cycle.nika 135/157, status.nika 100, drive.nika +13)
Files: crates/nikaia-std/src/runtime/raw_sinks.nika crates/nikaia-std/std.contracts crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/raw_sinks.rs crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/prover_scope.nika crates/nikaia-std/src/compiler/prover_state.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered/prover_scope.rs docs/specification/30-nikaia-tooling.md website/safe/index.html scripts/solver.nika tests/compiler/tests/an_argument_that_starts_with_a_slash_is_a_raw_sink.nika tests/compiler/tests/an_argument_that_starts_with_a_slash_is_a_raw_sink.stdout tests/compiler/tests/an_argument_of_process_run_is_a_raw_sink.nika tests/compiler/tests/an_argument_of_process_run_is_a_raw_sink.stdout tests/compiler/tests/the_program_of_process_run_is_a_raw_sink.nika
Commit: raw sinks: an argument of process::run that starts with / is an option too, "--" proves only - (ADR-raw-sinks-1 D18 item 6)
Body: process::is_operand refuses a leading "/" as well as "-" on every target. In the prover a literal "--" no longer proves what follows it. A path passes as "./" + name or as root.join(name).path().to_text() (D18 item 4); the NK1308 help names both characters and both forms. A name bound by an immutable let to a text starts where its value starts (ProverScope::starts, forgotten when that start's name is bound again): let kept = f"{repo}/x/{key}" is judged by repo, not by key. scripts/solver.nika no longer refuses its own absolute paths at run time: the guards on values from current_main/current_exe are gone, the key's files are listed by the shell under repo, and $NIKAIA must not start with - or /. Part III 17, the [allow] key line and website/safe state the rule.
Part: #2722
Tests: new an_argument_that_starts_with_a_slash_is_a_raw_sink (FAILED on the unfixed compiler target/bins/5195bfbd03f4/nikaia, passes now; covers outside /G:x refused, a name after "--" refused, a list with "--" first refused, "./"+name passes, a root-join path passes, Root::Dir(outside).path() refused, a let-bound "./" text passes, a let-bound text that starts with an outside name refused, an is_operand guard passes); re-blessed an_argument_of_process_run_is_a_raw_sink; 81 raw_sink/process_run/option programs pass under --both-settings; solver_targets, solver_fuzz and solver_run pass (all 3 failed after the is_operand change and before the solver.nika fix); test --std --filter operand passes; the lower-std fixpoint holds; cargo fmt --all clean
Gate: green
Deviation: item 6 is done for scripts/solver.nika only (it broke at run time); 25 warnings stay in agent/commit/cycle/status/drive, and the scripts/ total went from 162 to 187 (warn mode, nothing refused at run time; no allow or trusted: added)
Deviation: item 4 is not built: no run-time check of D18 exists under warn yet (#2694 item 4 is open); is_operand, the function such a check would call, now refuses "/"
Found: none
Needs: #2694
Changelog: Raw sinks: an argument of `process::run` that starts with `/` counts as an option too | `process::is_operand` refuses a leading `/` as well as `-` on every target, since a Windows program reads `/G:file` as an option. A literal `"--"` no longer proves the names after it. Pass a file as `"./" + name` or as a root's joined path. A name bound to a text now starts where its value starts (ADR-raw-sinks-1 D18 item 6).
Issue: fits I1-I13; item 4 depends on #2694 item 4 without saying `Needs #2694`; item 6 listed callers but did not say that the solver guards from ccb905bb9 fail at run time on absolute paths
Owner: none
Comment: #2694 With #2722, process::is_operand refuses a leading "/" too: the D18 run-time check under warn (item 4) should call it, and #2722 item 4 waits for that check
Friction: none
Disk freed: none; target/nikaia-project-tests 1.6G, / 6.4G free of 252G (84% used), no new cache entry over 100 MB
Reviewed: 878993a1d9a810c857c2d94e9829a6e5b30b679296d9a35e00effde74448db59
Pushed: local 653abd8bb92617e291dda18f88f53ceaf0917752
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Needs: #2694
