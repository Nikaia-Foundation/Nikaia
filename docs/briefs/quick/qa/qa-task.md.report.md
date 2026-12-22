Result: partial
Files: crates/unsafe/task-block/src/text.rs
Commit: task-block: Text::from_str_in copies nothing for an empty str, so String::from("") costs no push_str call
Body: since the winnow-grammar pin moves merged from develop (not this batch's commits) `String::from("")` in binding_reason called Text::push_str 265,216 times for nothing; `check --bounds benches/sum-chain.nika` counted 509.87M against 493.70M before the merge (callgrind). With the empty test: 494.03M. perfgate now: check.gate -3.09 %, check.chain -4.58 %, both green.
Pushed: local 21809c23d1c4541bf872e8cee61c5f3830bc176a
Tests: perfgate --only brc.nikaia,check.gate,check.chain: gate and chain green, brc.nikaia +2.16 % over 1 % (16469318 vs 16120481, was 16458673 before my change); task-block lib text tests pass; clippy no errors
Gate: green
Deviation: Miri check (scripts/check-unsafe-crates.sh) not run, cargo-miri is not installed here; the change is a branch around a safe call
Found: brc.nikaia +2.1 % over its 1 % limit: 82 % of its 16.5M instructions are winnow_grammar_rt::rt::accepted (the parse loop of the pinned grammar engine); the count was 16458673 before and after the text fix, so it comes with the winnow-grammar pin moves (882ddaa74, 470bf19db, 8af7a4c8a, 2bc1209cb) merged from develop; probe: `nikaia run scripts/perfgate.nika -- --only brc.nikaia`; suspected winnow-grammar rt, no decision yet; baseline is not raised
Needs: none
Changelog: none
Issue: complete
Friction: perfgate's check.* counts differ from a plain callgrind run (621M vs 494M for chain), so a bisect by hand needs the perfgate command
Reviewed: a475100b815613b3270a8c52d270a986115267cbb3bc49feaa4d770ed9c00c3c
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
