Result: done
Body: Not reproduced on develop (94b77e56f): examples/1brc.nika at 16 codegen units with brc.nika's project (skip-free-at-exit:on, proven checks removed, opt-level 3, incremental false, trust args/files), user-pool = 1, gen's 1 000 000 rows, callgrind --branch-sim=yes. The gen'd brc.rs was built against each winnow-grammar rev as is and with only the fold guard turned back on (codegen/expr.rs `let may_be_empty = true;`), with the same output (md5 afaaf7a4) each time. Ir: 9562bd0 157,695,900 skip / 173,309,077 guard; b9026e3 160,417,339 / 167,605,227; c4833cf 161,697,657 / 168,940,114; 3a1f20e 167,829,537 / 179,789,908. So the skip saves 7.2 to 15.6 Ir/row at 16 units on every rev, 3a1f20e included. The issue's 8fdaf9c -> 3a1f20e A/B changed five winnow-grammar changes at once (cut stash in registers, fold on a local copy, fixed-width runs as arrays, guard skip, cut_end), so its +1.5/row was never the guard's alone. No commit fixed it. The 1brc count is already pinned by benches/perf.baseline's `nikaia brc examples/1brc.nika` row (the driver's perf gate). A tests/compiler program cannot count instructions, so no test was added and nothing was committed.
Pushed: none
Tests: 6 callgrind runs of 1brc.nika at 16 units (figures in Body). nikaia build's binary 157,692,599 against the manual cargo build of the same manifest 157,695,900, so the harness is equivalent. No compiler change, no suite.
Gate: green
Deviation: To build item 3 (fix and add a tests/compiler test) not built: no defect is left. The pin is benches/perf.baseline's brc row, since a test program cannot count Ir.
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the suspected cause (the guard skip worsening fold_in_place_impl's 16-unit loop) is false: toggling only may_be_empty on 3a1f20e itself saves 12.0 Ir/row at 16 units (167.83 vs 179.79). The Found's A/B was 8fdaf9c against 3a1f20e, five winnow-grammar changes apart; broke I5: the Found lacked an isolated A/B of the change it blamed.
Owner: none
Comment: #3503 Not reproduced: at 16 codegen units, the fold guard skip alone saves 12.0 Ir/row on 3a1f20e and 15.6 on today's 9562bd0 (157.70 vs 173.31), same output. The +1.5 came from comparing 8fdaf9c with 3a1f20e, which differ by five changes. benches/perf.baseline's brc row pins the count. Close as not reproduced (no fix commit).
Friction: the generated project Cargo.toml points its bin at src/main.nika through the rustc wrapper, so a [patch] A/B with plain cargo needs `path` repointed at target/nikaia/gen/brc/brc.rs (cost 2 turns).
Disk freed: scratch targets removed (scratchpad 25M); target/nikaia-project-tests 2.0G; / 6.6G free; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-16: accepted; #3503 closed as not reproduced.
