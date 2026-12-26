Result: partial
Files: none
Commit: none
Body: Item 1 is built as winnow-grammar pull request #95 (branch claude/lookahead-first-byte, commit 33b3958f), open for the owner's merge. FirstBytes records per element the bytes where it matches and consumes and those where it matches and consumes nothing; peek(p) limits the second to first(p), a known follower intersects it, not(p) stays transparent. Rules are worked out in rounds from "unknown" until stable, in place of the memo, whose answer would depend on rule order once a peek stands before a cycle. Item 2 needs the merge. Left: (a) the pin in Cargo.toml, crates/unsafe/task-block/Cargo.toml and Cargo.lock, then the measurement again; (b) the last paragraph of benches/vcf/README.md, which describes the lookahead form's cost; (c) packages/parser-generator/src/first_bytes.nika brought in line with the new first_bytes.rs. Nothing is committed in Nikaia.
Pushed: none
Tests: winnow-grammar at the PR commit: cargo test --workspace --features rayon exit 0, scripts/test-edges.sh exit 0, clippy -D warnings, fmt and doc clean; the new test a_lookahead_is_not_entered_at_a_byte_it_cannot_match fails with the old first_bytes.rs (the group was entered at `c`: 1, not 0). scripts/compare-perf.sh: the same binary as main in every case, so it shows no loss and does not exercise the gain. PR CI: all jobs green except Miri (tree borrows), still running at the last look. Callgrind on benches/vcf/grammar.nika (56649 records of vcf.nika --input, opt-level 3, output identical), pin f148143 then the PR's engine: peek form 42108895 then 41429054, "#C" form 41428921 then 41428930, so 0.0003 % apart. No Nikaia test was run: no Nikaia file changed.
Gate: green
Deviation: none
Found: none
Needs: owner: merge winnow-grammar pull request #95 (peek(p) gives an alternative its first byte); then a second run moves the pin and does the items left in Body
Changelog: none
Issue: broke I9: To build lists only the pin lines after the merge, but packages/parser-generator/src/first_bytes.nika mirrors first_bytes.rs and benches/vcf/README.md describes the cost, and both change with the pin
Friction: measuring an unmerged winnow-grammar has no documented way: the compiler writes its own pin into the generated Cargo.toml, so NIKAIA_SYSROOT with a changed pin, and a .cargo/config.toml patch in the project, both silently count the old macro (two false "no gain" runs). A `cargo` wrapper first on PATH that adds --config 'patch."https://github.com/keywan-ghadami/winnow-grammar".winnow-grammar.path="DIR"' works; check that winnow-grammar-model has no `source` line in target/nikaia/build/Cargo.lock. Fact: Measuring | 2026-12-22, run issue-4572, this wrapper recipe
Disk freed: about 10 GB of this run's own scratch; target/nikaia-project-tests 4.0G, no new entry over 100 MB from this run
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-22: accepted partial; waits for the owner merge of winnow-grammar pull request #95, issue set blocked; the second run (pin, benches/vcf/README.md, first_bytes.nika) follows the merge.
