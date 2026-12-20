Result: done
Files: crates/nikaia-std/src/compiler/emit_pattern.nika crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_pattern.rs crates/nikaia-std/src/compiler/lowered/emit_grammar.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/grammar_rule_called_with_an_owned_text.nika tests/compiler/tests/grammar_rule_called_with_an_owned_text.stdout
Commit: A grammar rule taking a text is handed an owned String as &str
Body: emit_pattern_call and emit_members_handed now hand a value to a String rule parameter (lowered &str) as `&*(value)` instead of `&(value)`: a label (&str), an owned Text a function returned, a literal or a field all go in as &str (Text derefs to str). Other view types are handed `&(value)` as before. The cause the issue suspected held: `nikaia lower` showed `Key(tag = &(same(tag)))`.
Fixes: #3115
Tests: new grammar_rule_called_with_an_owned_text (call, literal, members key with an owned value) failed on the unfixed compiler (two NK1343, &&str vs &&Text) and passes now; nikaia test --filter grammar 108 passed; scratch probes print b, and `Typed[i64](same(tag))` (the MapLine[V](toml_path(h)) shape) and `Key(p.name)` run; lower-std fixpoint holds; pre-push green
Gate: green
Deviation: the TOML grammar of #2602 is not in the tree (uncommitted elsewhere), so its MapLine[V](toml_path(h)) was checked only through the same shape in a scratch probe, `Typed[V](tag: String)` called as `Typed[i64](same(tag))`, which prints 4
Found: none
Needs: none
Changelog: A grammar rule taking a `String` value takes an owned `String` a function returns, a literal or a field, not only a label; rustc no longer refuses it with NK1343 (#3115).
Issue: complete
Comment: #2602 The fix for #3115 hands a String rule parameter `&*(value)`, in calls and in members keys; `MapLine[V](toml_path(h))` should no longer draw NK1343
Friction: none
Disk freed: none (cache 1.7G, 7.3G free, no new entry over 100 MB)
Reviewed: 2fbf704b8117865437b976f856573e8873266e2a46e87aabb0f5de255f2e9aa9
Pushed: local 9ec250f5337bcd6b13860b2f677680d93df60a4e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-12-03: auto-accepted (Result/Deviation as written)
