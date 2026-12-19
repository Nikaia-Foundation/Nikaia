Result: partial
Files: none
Commit: none
Body: winnow-grammar fixed.rs dec_match: for min<max<=4, when max bytes are left, the optional digits go into the value with selects (cmov/adc) while the bytes before them are digits, and the per-digit tests are kept as the fallback at the input's end; tests DEC_SHORT agree and yield in tests/fixed_run_test.rs, plus a CHANGELOG entry; winnow-grammar commit bdf958f on branch claude/dec-short-branch-free (worktree in the scratchpad, based on origin/main 9562bd0 = the Nikaia pin), saved as docs/briefs/performance/issue-3548.winnow-grammar.patch (gitignored)
Fixes:
Pushed: none
Tests: winnow-grammar cargo test --workspace --features rayon all pass, clippy -D warnings clean, fmt clean; new tests pass on main as well (by design: the fallback in a fixed run hides a fast-path miscount, even a `more = d <= 9` mutation passes), so the measurement is what shows the change; examples/1brc.nika at cu1, one thread, 1M rows, callgrind --branch-sim=yes through CARGO_HOME [patch], output identical to naive: 149,482,218 -> 142,783,997 Ir (-6.70 a row), 1,018,976 -> 755,026 cond mispredicts (-0.264 a row), so Done-when's figure holds
Gate: green
Deviation: as the supervisor's 2026-12-13 comment ordered, item 2 is built in winnow-grammar, not as a Nikaia lowering; the regression test is a winnow-grammar test, and tests/compiler/tests/grammar_dec_short.nika comes with the pin bump
Found:
Needs: supervisor opens the winnow-grammar PR from docs/briefs/performance/issue-3548.winnow-grammar.patch; after the owner merges it, a run moves the pin in Cargo.toml and crates/unsafe/task-block/Cargo.toml, adds grammar_dec_short.nika and commits Fixes #3548
Changelog: 1BRC temperature parses without a branch on its digit count: winnow-grammar's dec<T>(digit{a,b}) with b<=4 counts its optional digits with selects; examples/1brc.nika -6.7 Ir and -0.26 mispredicts a row (with the pin bump)
Issue: wrong I7: the issue expected the saving from reading the digits as one word (SWAR), which measured +6.08 Ir a row (155,563,259) and gave the same mispredicts; per-digit selects save 6.70; broke I9: the PR and the pin move need GitHub and the owner's merge
Owner:
Comment:
Friction: none
Disk freed: target/unsafe-wg3548 and the scratch proj/target removed; target/nikaia-project-tests 1.3G, / 6.7G free (83%); no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: accepted 2026-12-14; winnow-grammar PR #83 opened from the patch, issue set to blocked until the owner merges it, then the pin bump finishes it.
