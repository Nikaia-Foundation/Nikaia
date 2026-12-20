Result: done
Files: crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_expr.nika crates/nikaia-std/src/compiler/project_check.nika crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/prover_state.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_expr.rs crates/nikaia-std/src/compiler/lowered/project_check.rs crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered/prover_state.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/nikaia.proofs docs/specification/30-nikaia-tooling.md tests/compiler/tests/an_argument_of_process_run_is_checked_where_it_runs.nika tests/compiler/tests/an_argument_of_process_run_is_checked_where_it_runs.stdout
Commit: process::run: an unproved argument is checked where it runs, a list element by element (ADR-raw-sinks-1 D7, D18)
Body: Commits: 20ef6187 prover (v[i] = x fills v from outside, a soundness fix; a then-block is_operand guard and a list built of proved elements are handed back by the function), 83fd1c5c scripts (drive, agent, perfgate: every option site proved, none left in scripts/ or tools/), this one: run4.patch merged by hand into #2773's carried sites (raw_sink_checked_part keeps raw_sink_carried_param, keyed by the whole argument), step3's edits (raw_check_options() = -4, a bound or handed-on Vec checked element by element under warn, the first refused element named).
Fixes: #2694
Tests: an_argument_of_process_run_is_checked_where_it_runs (new; on $NIKAIA_OLD it ran -rf and --x unchecked), an_argument_of_process_run_is_a_raw_sink (3 new cases; on $NIKAIA_OLD then-guard and list warned, args[1] = name went unflagged), agent_script, drive_cleanup, drive_actions, perfgate_baseline, perfgate_trust and 13 raw-sink tests all pass --both-settings; nikaia check of every scripts/*.nika and tools/*.nika: 0 errors, 0 option NK1308; pre-push green
Gate: green
Deviation: agent.nika's flag values go through agent_word (throws unless is_operand), not --flag=value, so agent_script's fake claude and its output stay as they were
Found: a parameter pushed into a list that reaches process::run draws no NK1308 at the caller, on HEAD and $NIKAIA_OLD: `use std::io` `use std::process` `fn bound(name: String) throws { let mut args: Vec[String] = ["plain"]; args.push(name); print(process::run("echo", args).stdout) }` `fn main() throws { let name = io::read_line() ?? ""; bound(name.clone()) }` gives no warning under `nikaia check`; it should draw NK1308 at `bound(name.clone())` as `process::run("echo", [name])` in bound does (ADR-raw-sinks-1 D18 item 3, a parameter carries the sink); suspected: prover_walk.nika raw_sink_option_pushed returns 0 for a parameter and records no carried site (settle: raw_sink_carried_param on the pushed item)
Needs: none
Changelog: process::run: an argument from outside is checked where it runs under raw-sinks = "warn" (a bound or handed-on list element by element); v[i] = x now taints v; functions hand back an is_operand guard of their then-block and a list built of proved elements
Issue: complete
Friction: other sessions' cargo builds and lower-std runs share target/, so each cycle waited on them; disk at 2.8G free, so the project-tests cache was deleted
Disk freed: target/nikaia-project-tests removed (2.8G free on /, 93% used)
Reviewed: 8d9f29f5b9ad49e67266a221769a74a062a77d8276bab48908a5375d69c69060
Pushed: local cebfe4f597880d8e7806aa179c0e90a8a9426996
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-12-03: auto-accepted (Result/Deviation as written)
