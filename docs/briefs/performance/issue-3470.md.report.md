Result: done
Files: benches/brc/brc.nika benches/brc/README.md tests/compiler/tests/bench_brc_tsv_disagrees.nika tests/compiler/tests/bench_brc_tsv_disagrees.stdout
Commit: brc.nika --tsv leaves out a foreign program that disagrees with naive instead of ending the count
Fixes: #3470
Body: lehuyduc disagrees at 200000 rows natively too, at every build (v3, v3-1, authors), under callgrind with and without --trace-children, on one line: `Zenxanmivik=-40.0/5.9/50.0`, where naive prints 6.0. The mean is 26894 tenths over 452 rows, exactly 5.95. The official rounding sends a tie toward +infinity. lehuyduc computes `std::round((double)sum / 10.0 / cnt * 10.0)` (main.cpp:510,651), and the division lands just below 59.5, so it rounds down. gen is seeded, so CI's input is this one; the 1M-row input of the table holds no such tie. In --tsv, `counted`/`lehuyduc_counted` return null on a disagreement, and `history_row` leaves a foreign row (ai1, ai2, human-*) out with `SKIP: <variant> (<units> units) under callgrind disagrees with naive` on stderr. A disagreeing Nikaia program or naive prints FAIL and exits 1. The Markdown table keeps `count`/`count_lehuyduc` as before. New `--dry-run --dry-disagree A,B` for the test; README note beside the lehuyduc rows. Workflow unchanged: brc.nika now exits 0, so the step writes rust-brc.tsv (without lehuyduc rows, so lehuyduc is rebuilt and recounted each day and skipped again).
Pushed: local 20e8b9979a0c8a535158632adc8aa9dceb210210
Tests: bench_brc_tsv and the new bench_brc_tsv_disagrees pass (`nikaia test --filter bench_brc_tsv`). Fails-before: the old brc.nika given the same arguments prints the ai2/lehuyduc rows (4 matching lines) and exits 0. lehuyduc checked by hand at 200000 rows, natively and under callgrind. pre-push green.
Gate: green
Deviation: The workflow is not changed: it needs no change once brc.nika exits 0. The Done-when dispatch on main needs GitHub, so it is the supervisor's.
Found: In a `throws` function, a tail `match` whose arms all `return` gets wrapped in `Ok(..)`, and rustc warns "Unreachable call." Probe: `fn f(x: i64?) -> String throws {\n\tmatch x {\n\t\tnull => {\n\t\t\teprintln("none")\n\t\t\treturn String()\n\t\t},\n\t\tc => return f"{c}",\n\t}\n}\nfn main() throws { println(f(1)) }` prints `1` then `warning: Unreachable call. --> main.nika:2:2 match x {`. It should give no warning, since every arm leaves. `nikaia lower` shows `Ok(match x { None => { ...; return Ok(String::new()); }, Some(c) => return Ok(format!("{}", c)), })`. Arms of bare `return`, without a block, warn too; the same function without `throws` does not. Traced: crates/nikaia-std/src/compiler/emit_function_body.nika, the `wrap` condition (excludes a throw tail and a forever loop, not a match whose every arm diverges). benches/brc/brc.nika `history_row` shows this warning today.
Needs: none
Changelog: Benchmarks: the daily 1BRC count no longer ends when a foreign program disagrees with naive; its row is left out with a SKIP line (lehuyduc rounds a mean that ties at x.x5 down, at 200000 rows).
Issue: wrong I7: neither valgrind nor the fork is the cause; lehuyduc's float rounding of a tie mean disagrees natively too; wrong I3: `humans_agree` does not run in `--tsv` (only the Markdown table calls it), so no native check passed in that run; broke I9: Done when needs a workflow dispatch on GitHub
Owner: none
Comment: #3470 Cause: lehuyduc rounds the tie mean of Zenxanmivik (26894/452 = 5.95) down to 5.9, by float division, at 200000 rows; natively too, not valgrind. brc.nika --tsv now skips a disagreeing foreign row. Please dispatch bench-history.yml on main to check the brc rows and rust-brc.tsv.
Friction: `match` with a `process::exit(1)` arm draws NK1104 (`fn f(x: i64?) -> i64 throws { match x { null => { process::exit(1) }, c => return c } }`), and `if x == null { process::exit(1) } return x` is NK1104 too: exit does not end the path, so a nullable count could not be narrowed after a stop. I split it into a bool helper.
Disk freed: none (target/nikaia-project-tests 2.7G, / 8.0G free, no new cache entry over 100 MB)
Reviewed: bd7b73dce6556929829fdd8d63d674f508d31bb7369d35e63000d8eccf5e5f31
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-08: auto-accepted (Result/Deviation as written)
