Result: done
Files: tests/compiler/tests/grammar_dec_short.nika tests/compiler/tests/grammar_dec_short.stdout
Commit: Test dec[iN](digit{a,b}) of at most 4 digits, the branch-free read of winnow-grammar da60154
Body: The branch-free dec (winnow-grammar #83, dec_word for min < max <= 4) came with the pin 81fa09b65; this commit adds item 2's test (word path, field at the input's end, too few and too many digits, i32 and i16) and closes the issue on item 3's count. examples/1brc.nika, 1,000,000 rows of target/brc-bench, one thread, codegen-units 1, opt-level 3, bench settings of benches/brc/brc.nika, callgrind --branch-sim=yes, HEAD fb04b9cb8, older winnow-grammar put in through a CARGO_HOME config [patch] (a project's .cargo/config.toml is not read), output equal in all three: pin 9562bd0 151,523,338 Ir 1,018,864 mispredicts; 97dad3c (#82 #84 without #83) 146,974,941 Ir 1,019,668; da60154 (HEAD) 141,994,343 Ir 782,045. So the pin moved -9.53 Ir and -0.237 mispredicts a row, #83 alone -4.98 Ir and -0.238; against the issue's table (150.0 Ir, 1.02) HEAD is 142.0 Ir and 0.78 mispredicts a row.
Fixes: #3548
Tests: grammar_dec_short passes with --both-settings; it pins output, which the older dec gave the same, so there is no fails-before (a perf change); pre-push green
Gate: green
Deviation: item 2 not built in Nikaia (replaced by winnow-grammar PR #83, as the 2026-12-13 comment decided); only its test is added here
Found: none
Needs: none
Changelog: none (perf of dec{a,b} came with the winnow-grammar pin 81fa09b65; it can be named there: "Grammar `dec[iN](digit{a,b})`, b <= 4, reads without a branch on its digit count: examples/1brc.nika -5.0 Ir and -0.24 mispredicts a row")
Issue: wrong I7: its item 1 assumed the 12 Ir lay in a Nikaia lowering, but they were winnow-grammar's dec_match; rules-gap: the Done-when threshold names no baseline, and #83 alone (4.98 Ir) is under it while the pin move and the issue's own table are above it
Friction: a before figure for another winnow-grammar rev needs CARGO_HOME=<dir with registry/git symlinks and config.toml [patch]>; NIKAIA_SYSROOT with an edited Cargo.toml mixes two winnow-grammar versions (NK1343), and the project's .cargo/config.toml is ignored
Disk freed: 76M scratch builds removed; target/nikaia-project-tests 1.4G, / 22G free, no new cache entry over 100 MB
Reviewed: 1c8d2bb04466780474184241be76b115dbbcd66319098a01263b5d83798ba617
Pushed: local 77abe7f4ed9f6e6cd07f50686ee5d59b3a38fa5a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
