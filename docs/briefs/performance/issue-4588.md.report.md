Result: done
Files: benches/perf.baseline benches/compile/drive.frozen benches/compile/gate.frozen docs/measuring.md scripts/drive.nika scripts/perfgate.nika tests/compiler/tests/perfgate_baseline.nika tests/compiler/tests/perfgate_baseline.stdout
Commit: Perf gate: compile rows check frozen inputs and are held to instructions per token
Body: check.drive and check.gate check copies of the two scripts taken at 95c726f1b (`benches/compile/*.frozen`; not named .nika, so the formatter, warnings and corpus scans pass them over). A compile row records `<count>/<tokens>`; a new `reads` line names the files its check reads (strace: the program alone; std only through its embedded ledger std.contracts), and scripts/tokens.nika counts them, a ledger's comment lines left out. perfgate prints the rate beside the count. No recorded count was changed on either basis; only tokens and the two digests (the path in the output) are new. The aarch64 counts are kept because the programs are byte-identical to those counted; CI's ARM run is the first to check them. Limit of the per-token rule: a ledger token costs far less than a program token, so an unused std module of 40 functions (720 tokens) costs check.gate about 0.7 % and lowers its rate by 2.5 %, which leaves room for a checker slower by about that much; perfgate prints `count over 2%` when the count alone passes the tolerance, and fails nothing.
Fixes: #4588
Tests: scratch release build of HEAD, callgrind-x86_64: unmodified check.gate -0.25 %, check.chain +0.02 %, check.drive +0.01 %, green; with 40 unused std functions in the ledger and a function added to scripts/drive.nika and scripts/gate.nika, check.gate +0.42 % count and -2.49 % per token, check.chain +1.14 % and -2.08 %, green (check.drive not counted in this probe); with every source parsed twice more, check.gate +11.19 % and check.chain +9.65 % per token, red. These three ran before the rule that red needs the count over too, which changes none of their verdicts; the final script counts check.gate -0.27 % and check.chain +0.01 %, green. nikaia test perfgate_baseline (new cases: source grew, grew and slower, shrank, shrank and slower, no reads line), perfgate_trust and drive_perf_lines passed; perfgate --digests green; pre-push green. No Rust and no compiler source changed, so no clippy, build or lower-std
Gate: green
Deviation: a compile row is red only when its rate and its count are both over the tolerance, not the rate alone: a std that shrinks by a module raises the rate with no slower checker, and would turn the row red (the line then says `rate over 2%`)
Found: none
Needs: none
Changelog: The performance gate's compile rows check frozen copies of the scripts and are held to instructions per token of the source read, so a growing script or `std` no longer turns them red
Issue: rules-gap: a per-token figure over program and std together weighs a cheap ledger token like a program token, so std growth hides a slower checker (720 unused ledger tokens lower check.gate's rate by 2.5 % and cost 0.7 %); the issue did not say what holds then
Friction: none
Disk freed: 2.2G scratch build deleted; target/nikaia-project-tests 4.0G, 8.9G free on /; no new cache entry over 100 MB
Reviewed: e198620a31c3460b43c8406e76f5f676784d75c1977b264805d48ae7a3c07411
Pushed: local 3098605994fe54b2ed94eecc4c7692216e6d8355
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-22: auto-accepted (Result/Deviation as written)
