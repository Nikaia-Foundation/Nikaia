Result: blocked
Body: reproduced on HEAD 69e21888d (target/fast/nikaia, built after it): a scratch package `[package] name = "ct2827"` with `fn sum_to(n: i64) -> i64 { let mut s = 0; for i in 0..n { s = s + i + 1764587000 }; return s }`, `comptime A: i64 = sum_to(10)`, `comptime B: i64 = sum_to(20)`, `comptime C: i64 = sum_to(30)` and a `fn main() throws` printing them, `nikaia run`, leaves 3 directories under target/nikaia/build-time/comptime/, each with its own main.rs, run and answer (11:21:51-11:21:52); ADR-321 D4 expects one crate per package, compiled and run once. Traced: the checker asks for each value on its own (crates/nikaia/src/comptime_run.rs `compute` -> comptime_tree.nika `comptime_value_computed` -> `comptime_computed`, which builds `sub_program` for that value with earlier values inlined through `known`, then `comptime_driven`/`cr_with_driver` and `host.run_comptime`); comptime_bundle.nika changed since the Found only in dfb27ed41 (library naming), so the Found holds on develop
Pushed: none
Tests: probe above on target/fast/nikaia (HEAD 69e21888d): 3 values, 3 crates; nothing built, no test run
Gate: green
Deviation: none
Found: none
Needs: supervisor decision: ADR-321 D4 as one crate per package is a redesign across several passes that the issue gives no To build items for. Open choices: (1) the checker computes values on demand, so a batch must collect the package's comptimes (written types, D2 rule per value) before or at the first request; (2) a value that cannot be lowered or crossed, or is forbidden, is either left out of the batch and run alone, or refuses the batch; (3) a stop (NK1152/NK1244) ends the shared run, or each value runs under its own counters reset (D11) and recovery; (4) earlier values feeding later ones (`comptime_worked_out_ahead`, Part II 10.2) get an order inside the crate instead of being inlined literals; (5) the per-value answer cache (#2149) stays the key, and only the misses are batched; (6) a dependency-home value (ADR-321 D13) gets a crate per home package. no decision yet
Changelog: none
Issue: broke I9: a redesign filed as a bug with the generic three items (reproduce, fix, test); it needs numbered items, one pass each (collect the batch, a multi-value driver in cr_with_driver, the host's batched run and answers, the fallbacks), each settling choices (2)-(6) above; broke I8a: the cost (116 s for 37 values) has no measure of what a batch would save (rustc per crate against the shared dylib, D3)
Comment: #2827 Reproduced on 69e21888d: three comptime values in a scratch package give three crates under target/nikaia/build-time/comptime/ (main.rs, run, answer each). Cause traced: comptime_run.rs `compute` asks for one value at a time; comptime_tree.nika `comptime_computed` builds and runs one program per value. A batch needs decisions on what to do with values that are forbidden or can't be lowered, how a stop works in a shared run, how earlier values are ordered, and the crate per home package. The run stopped before building; it needs numbered To build items.
Owner: none
Friction: none
Disk freed: scratch package target removed; target/nikaia-project-tests 2.0G, / 11G free; no new cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Needs: #3031
