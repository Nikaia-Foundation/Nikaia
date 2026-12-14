Result: done
Files: Cargo.toml Cargo.lock crates/unsafe/task-block/Cargo.toml crates/unsafe/task-block/Cargo.lock benches/yaml/README.md
Commit: winnow-grammar 9562bd0: an arm that begins with a capture is skipped where its first byte does not stand
Body: Moves both winnow-grammar pins (and both Cargo.lock files) from b9026e3 to 9562bd0, the merge of keywan-ghadami/winnow-grammar#81, so first_bytes gives text(p)/bytes(p)/intern(p) the set of p and yaml's Props (`s:text(TagForm)`) is skipped before every key and node. It also takes in b1c2b29 (cut_end_pop by value, #3504). On large Props runs 733 times (551,589 before), own cost 42.4 -> 0.1 M; Double 36,626 times (one per line with a `"`). Checks off, callgrind, millions, outputs byte-identical on all four inputs: events large 2,223.1->2,153.7, deep 61.97->59.34, scalars 92.98->92.84, small 0.623->0.621; load large 3,779.9->3,660.5, deep 85.31->82.85, scalars 95.17->94.80, small 0.743->0.738 (opt-level 3, LTO, one codegen unit, at 6c18b973, before = $NIKAIA_OLD). Figures are in benches/yaml/README.md.
Fixes: #3192
Pushed: local 7608e7c07bb2f0baf06244ba00921b7f5574017a
Tests: cargo build --profile fast ok; lower-std left lowered/ unchanged; `nikaia test --both-settings --filter grammar` in tests/compiler: 129 passed, 0 failed; pre-push green; the yaml events/load outputs on small/large/deep/scalars cmp-identical before and after. No fails-before test: this change is a pin bump, and grammar_choice_first_byte (bb46bd553) pins the behaviour
Gate: green
Deviation: tests/build-time (the compiler's own grammars) and the suite input not counted; the change only adds a byte test that skips arm calls, the same guard the other arms already have
Found: none
Needs: none
Changelog: Grammars: an alternative that begins with `text(..)`, `bytes(..)` or `intern(..)` is skipped when the next byte cannot start it (winnow-grammar 9562bd0); yaml events on the 10 MB input 3 % fewer instructions, load 3 % fewer
Issue: broke I9: item 1 was already built in winnow-grammar when the issue was set ready; wrong I7: the guard is decided in winnow-grammar's first_bytes, not in emit_grammar.nika
Owner: none
Comment: none
Friction: none
Disk freed: scratch bench builds removed; target/nikaia-project-tests 4.8G, / 4.8G free, no new cache entry over 100 MB
Reviewed: 036bbbe424dca423ef736874116ec024552e0b0f608d0c07f221c0964a40f33c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
Supervisor: 2026-12-12: auto-accepted (Result/Deviation as written)
