Result: done
Gate: green
Tests: the known test a_filter_after_a_map_over_a_literal_range_counts moved into tests/ and widened with the issue comment's two forms (in place `(0..<100).map(..).find(fn(i) { big(i) })`, kept `let r = 0..<100; r.find(..)`), .stdout `93`/`51`/`51`, --both-settings ok; on target/fast/nikaia built from 30f9e4c15 the first form drew NK1343 (mismatched types, consider dereferencing the borrow); on an intermediate build with only the check_numbers4 change the kept form still drew NK1343 at `r.find(fn(i) { big(i) })` (run as scratch probes, no stash in the shared checkout); filters range 22, filter 13, map 159, chain 42, zip 6, lines 45, catch 68, fail 119, tuple 107, throws 33 all ok with --both-settings; test --std --filter grammar_ 21 ok; lower-std fixpoint holds; cargo fmt, clippy -D warnings, pre-push green
Deviation: lowered.rs is committed with the digest of this commit's lowered set; nikaia.proofs (lower-std's proof cache) goes with the #2974 commit
Found: none
Needs: none
Changelog: A range between two literals walks a number of its own: a `filter`, `find` or other step after a `map` over `(0..<100)`, and a step over such a range kept in a name, hand their lambda the item as a copy, no longer failing in rustc (ADR-285 D1, D34)
Issue: fits I1-I13; I7 confirmed: open_walks held no entry for a range between two literals, so the map over it had no open walk and filter_patterns was not written
Friction: none
Body: check_numbers4.nika open_literal_receiver: a range receiver between two number literals (no open number at either end) gets an open number of its own, keyed below every byte by the node as a list literal's is, in open_literal_lists so its literals carry the type, given both ends, and becomes the receiver's open walk; the map's lambda value is then that number's walk and the filter/find after it binds `|&x|`. check_core_stmt.nika: `let r = 0..<100` (no type, not mut) gets the same open number as the name's open element, so `r.find(fn(i) { .. })` copies too. No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/check_numbers4.nika crates/nikaia-compiler/src/lowered/check_numbers4.rs crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered/check_core_stmt.rs tests/compiler/tests/known/a_filter_after_a_map_over_a_literal_range_counts.nika tests/compiler/tests/known/a_filter_after_a_map_over_a_literal_range_counts.stdout tests/compiler/tests/a_filter_after_a_map_over_a_literal_range_counts.nika tests/compiler/tests/a_filter_after_a_map_over_a_literal_range_counts.stdout
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: A step after a map over a range of two literals copies its item
Fixes: #2968
Reviewed: ec0d6aeb6b7c4c946b62c3e17316ac076bc8c5b21de1b8586db7555c3b3f7707
Pushed: local bc47d7b6be80ff0b1ee744ca2305d82befcbdf67
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
