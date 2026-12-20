Result: done
Files: scripts/raw_sink_variants.nika tests/compiler/tests/raw_sink_variants_one_test.nika tests/compiler/tests/raw_sink_variants_one_test.stdout
Commit: raw_sink_variants.nika: rewrites of each NK1308 test that must stay refused
Body: Commit acfca341 adds scripts/prover_fuzz.nika (21 loop shapes from a seed, run with `nikaia test` at off --bless, then at on; names a proved check that fails, a refusal by a claim shown false, or an output that differs at on). This commit adds scripts/raw_sink_variants.nika: for each NK1308 site of the 31 tests it checks a bound, helper, call and plus variant, and moves each path guard to a copy and to a literal; a variant with fewer NK1308 is printed as lost. Both write only under target/.
Fixes: #2730
Tests: prover_fuzz_names and raw_sink_variants_one_test pass with --both-settings; prover_fuzz --seed 1 --count 200 runs to the end in 1m29s: 13 found, 0 failed otherwise; raw_sink_variants over all 31 tests: 262 variants, 257 kept NK1308, 0 lost, 5 not checked (the rewrite drew another error); pre-push green
Gate: green
Deviation: the first leg builds at --optimization=remove-bounds-checks:off,remove-overflow-checks:off as ADR-proof-kani-v1 D7 (changed 2026-12-11) and ADR-002 D5 now say, not with -C debug-assertions=on as the issue says; a refusal with a claim shown false also counts as found, since the generator writes only correct programs
Found: NK1207 refuses a correct `while` loop whose body is never reached: `fn main() throws { let xs: Vec[i64] = []; let mut j = 0; let mut s = 0; while j < xs.len() { s += xs[j]; j += 1 }; println(f"{s}") }` (one statement per line) gives "error[NK1207]: `xs[j]` is out of bounds every time it is reached ... `j` is -1, `xs.len()` is 0" and should print 0 (the read is never reached; j starts at 0 and only grows). The same with `[38]` and `while j + 1 < xs.len() { s += xs[j + 1] - xs[j] }`, `while j < xs.len() - 1 { s += xs[j] }`, `[38, 4]` with `while j + 2 < xs.len()`, and `while j < xs.len() && xs.len() < 3 { xs.push(xs[j] % 7) }` on an empty `mut xs` all fail; the `for i in 0..<xs.len() { s += xs[i] }` form on `[]` prints 0, and `[5]` with `while j < xs.len()` prints 5. Seed: prover_fuzz --seed 1 --count 200 finds it 13 times (p1_019, p1_025, p1_052, p1_066, p1_080, p1_114, p1_139, p1_146, p1_152, p1_157, p1_168, p1_179, p1_186). Cause suspected: the refutation in prover_solver.nika ("the values that show a claim false every time it is reached") does not have the counter's lower bound j >= 0 at the loop head, so it picks j = -1; to settle, print the facts it gets at the loop head for this probe. Binary target/fast/nikaia at HEAD 75624392dc
Needs: none
Changelog: Tools: prover_fuzz.nika runs generated loop programs at off and at on to find wrong proofs, and raw_sink_variants.nika checks that rewrites of each NK1308 test stay refused (#2730)
Issue: stale I3: the issue counts 19 tests with NK1308, there are 31; it orders -C debug-assertions=on, which ADR-proof-kani-v1 D7 replaced on 2026-12-11
Owner: none
Comment: #2730 prover_fuzz --seed 1 --count 200 found 13 programs, all one defect: NK1207 on a while loop whose body is never reached, the read refused with the counter at -1 though it starts at 0; raw_sink_variants over the 31 NK1308 tests: 262 variants, none lost NK1308
Friction: the error output of `nikaia test` goes to stderr after stdout's `test result` line, so a failure block parsed from stdout + stderr is empty; prover_fuzz merges the streams with `sh -c ... 2>&1`
Disk freed: target/rsv-try, target/rsv-try2; target/nikaia-project-tests 534M, / 11G free of 252G; no new cache entry over 100 MB
Reviewed: 79de4b67b8823bcdab8b7844f5fbb73bc48dc593371fd1aeaf2b95bd90748128
Pushed: local aa886edc70c88808db5174c85fcd23a0df3ada03
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-12-12: auto-accepted (Result/Deviation as written)
