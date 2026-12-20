Result: partial
Files: crates/nikaia-std/src/runtime/raw_sinks.nika crates/nikaia-std/src/runtime/lowered/raw_sinks.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/nikaia.proofs crates/nikaia-std/src/process.rs crates/nikaia-std/std.contracts docs/builder-facts.md
Commit: std: the list of shells, interpreters and runners, with runner option tables (ADR-raw-sinks-1 D19)
Body: To build 1 and the runner part of 2: process::shells/runners/is_shell/is_runner (base name, case and .exe ignored) and runner_options/runner_operand (option table per runner; -1 fails closed on an unknown option, env -S/--split-string, sudo -s/-i, an option lacking its value). The prover, run-time throw, help, test and docs are saved in docs/briefs/safety/issue-2723.wip.diff and .wip.test.nika, not landed, because the default warn would make our own driver throw at run time.
Part: #2723
Tests: probe: is_shell("/bin/BASH.exe") true, is_shell("git") false; runner_operand env [LC_ALL=C sh] 1, sudo [-u root sh] 2, timeout [-s KILL 5 sh] 3, timeout [--signal=KILL 5] 2, nice [-10 sh] 1; env [-S sh], sudo [-s], env [--frobnicate], sudo [-u] -1; lower-std fixpoint clean; clippy -p nikaia-std --all-targets -D warnings clean; pre-push green
Gate: green
Deviation: the prover half of D19 (NK1308 shell kind, warn throw, help, 13-case test, Part III 17/13.3 and website/safe text) is not committed; it is in docs/briefs/safety/issue-2723.wip.diff, and emit_expr's shell_refusal argument needs ::std::convert::Into::into around it (rustc NK1343 without it)
Found: none
Needs: supervisor decision: our scripts take shell command lines by interface (drive.nika --merge-fetched LOWER BUILD BADGES, NIKAIA_DRIVE_MERGE_STEP, the merge check command, --proved-summed running sh SCRIPT, perfgate and lower_mine scripts), which have no shell-free spelling; the D19 scan finds 219 sites (benches hello 53, yaml 40, brc 19, par-map 17, game 17, wide-ops 11, overlap 10; scripts drive 31, perfgate 10, lower_mine 4, ledgers 3, analysis_cost 3, release 1), 9 of them direct run-time throws under warn (drive.nika 1292 2018 2267 2984 3057 3746 4317 6975, analysis_cost.nika 443)
Changelog: std gains process::shells, runners, is_shell, is_runner, runner_options and runner_operand, the list of ADR-raw-sinks-1 D19; the prover check comes later
Issue: fits docs/issues.md, but To build 6 assumes every script form can be written without a shell, and the driver's hooks are shell command lines by design
Comment: #2723 std list committed (process::shells/runners/is_shell/is_runner/runner_options/runner_operand). The prover, run-time throw, help, test and docs wait in docs/briefs/safety/issue-2723.wip.diff, .wip.test.nika/.stdout and .wip.findings.txt (219 findings, 9 direct: drive.nika 1292 2018 2267 2984 3057 3746 4317 6975, analysis_cost.nika 443); landing them needs the driver's shell hooks decided
Friction: a new std fn used by the compiler's own .nika gives NK1171 on the first lower-std because the binary embeds the old std.contracts; it needed a stub bootstrap round (lower-std plus a build), about 10 turns; now in docs/builder-facts.md
Disk freed: none; target/nikaia-project-tests absent, / 6.7G free (83 % used), no new cache entry over 100 MB
Reviewed: 7c0ea8476d1f84d46b8a63f59863c1ba66869f3fe81eaf5ea086ec3d221d1454
Pushed: local 52d677a66719501aa4dfb8c371dda1530f2dedd6
Supervisor: 2026-12-12: accepted as partial; the std list lands, the prover half (issue-2723.wip.*) waits for the owner's decision on how our scripts' shell hooks (driver merge/check steps, perfgate, lower_mine) satisfy D19: argv or .nika hooks, or entries in scripts/NAME.allow.toml (D20). #2723 is set to `decision`.
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
