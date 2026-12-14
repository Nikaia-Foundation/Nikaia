Result: partial: items 1 and 3 hold at HEAD and with the branch; item 2's gain waits for the winnow-grammar merge and a pin bump (both pins to the merged main commit, figures into benches/yaml/README.md, `Fixes #3192`)
Files: tests/compiler/tests/grammar_choice_first_byte.nika tests/compiler/tests/grammar_choice_first_byte.stdout
Commit: tests: a choice whose arms begin with captures parses as before (Part of #3192)
Body: The per-arm guard of item 1 has been in place since winnow-grammar 9d2782e (pinned at b9026e3): on large, Double is called 36,626 times (the lines with a `"`), not 550,856. Item 2's cause was in winnow-grammar, not emit_grammar.nika: `first_bytes` gave no set to a builtin called with arguments, so yaml's `Tag = s:text(TagForm)` left Props and Key's first arm unguarded. The winnow-grammar branch claude/first-bytes-captures (2131c53, off main b1c2b29) gives text(p)/bytes(p)/intern(p) the set of p, with a model unit test (fails before: [None, None, None, Some(z)]) and a CHANGELOG entry. This commit adds a soundness test: arms that begin with captures, an optional capture and a predicate arm parse as before.
Part: #3192
Pushed: local bb46bd553ad3170ec33dcad9770ed39f825bd3ea
Tests: grammar_choice_first_byte --both-settings ok on HEAD's engine, and its stdout is the same with the patched engine (CARGO_HOME [patch]); it is a behaviour pin, which passes before by design. winnow-grammar `cargo test --workspace --features rayon` green, clippy -D warnings clean. Callgrind, checks off, b9026e3 vs b9026e3+patch, outputs identical: events large 2,314.3->2,245.1 M, deep 62.84->60.20, scalars 93.24->93.08, small 0.634->0.624; load large 3,874.0->3,755.1, deep 87.29->84.84, scalars 95.95->95.54, small 0.749->0.742; Props calls on large 551,589->733, Tag 552,322->733. Suite input and tests/build-time not counted.
Gate: green
Deviation: items 1-2 built in winnow-grammar's first_bytes.rs (where the guard is decided), not in emit_grammar.nika; the suite input and tests/build-time not measured; the README figures wait for the pin bump
Found: none
Needs: owner: open and merge a pull request of winnow-grammar branch claude/first-bytes-captures (2131c53) into main; then a run bumps both pins (Cargo.toml, crates/unsafe/task-block/Cargo.toml) to the merged commit with the figures above and `Fixes #3192`
Changelog: none (no behaviour change in Nikaia until the pin bump)
Issue: wrong I7: emit_grammar.nika does not decide the guard and a predicate arm does not turn it off for the choice; winnow-grammar's first_bytes guards each arm itself, and only builtins with arguments (text/bytes/intern) had no set; broke I9: item 1 was already built (winnow-grammar 9d2782e) when the issue was set ready
Owner: Will you open and merge a winnow-grammar pull request for branch claude/first-bytes-captures (a capture's first bytes, Nikaia #3192)? I have no GitHub access to open it.
Comment: #3192 Run 2026-12-12: item 1 already holds (winnow-grammar 9d2782e; Double 36,626 calls on large). Item 2's cause: winnow-grammar first_bytes gave `text(p)` no set; fixed on winnow-grammar branch claude/first-bytes-captures (2131c53): Props 551,589->733 calls, events large 2,314.3->2,245.1 M, load large 3,874.0->3,755.1 M, every input fewer, outputs same. Left: merge, pin bump, README figures.
Friction: a program build takes winnow-grammar's source baked into the compiler (NIKAIA_RUNTIME_WINNOW_GRAMMAR) and reads no project .cargo/config.toml, so an A/B of an engine change needs a scratch CARGO_HOME (links to /root/.cargo/registry and git) whose config.toml holds a [patch] for the git URL; a NIKAIA_SYSROOT with a path pin fails with E0277 (two engine copies)
Disk freed: 4.7G of scratch builds; target/nikaia-project-tests 4.6G, / 9.8G free, no new entry over 100 MB
Reviewed: 4e2457e04a00572608cff5bd50c08564ca2dbd30f3c12ebfc8c7a636d71df51d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
