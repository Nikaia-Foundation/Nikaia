Result: done
Files: crates/nikaia-std/src/compiler/check_grammar.nika crates/nikaia-std/src/compiler/check_words.nika crates/nikaia-std/src/compiler/lowered/check_grammar.rs crates/nikaia-std/src/compiler/lowered/check_words.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/grammar_an_unknown_rule_is_refused.nika tests/compiler/tests/grammar_an_unknown_rule_is_refused.stderr
Commit: check: a grammar naming a rule it does not have is refused with NK1171, not by the generated parser (NK1178)
Body: grammar_values refuses a bare Pattern::Ref (no args, no generics) that names no rule of its grammar and is not one of the built-ins. The built-ins are one list, grammar_built_ins() in check_grammar.nika: Part II 10.8, plus byte, WS and bare number types. The help names the nearest rule or built-in (nearest_name, now sync), else "Declare the rule, or use a built-in of Part II 10.8.". The new test covers a misspelled rule and a misspelled built-in (alpha for alpha1).
Fixes: #2245
Tests: grammar_an_unknown_rule_is_refused failed before the fix ($NIKAIA_OLD: "Undefined rule: 'nmae'", then the cargo build fails), passes now with --both-settings; nikaia test --filter grammar 98/98; the 19 grammar tests without "grammar" in their name 19/19; lower-std fixpoint holds (lowered diff hash the same after a second run); pre-push green; every grammar outside tests/compiler (std, packages, examples, tests/errors) checked: only tests/errors/E2.nika (d:nosuchbuiltin) is now NK1171, and its harness only parses it.
Gate: green
Deviation: the built-in list includes bare number types (i32 i64 u8 u32 u64 f32 f64; grammar_stream_counted uses n:i64), which Part II 10.8 does not list. reference_type keeps its own built-in arms and does not use the list.
Found: none
Needs: none
Changelog: Grammar naming an unknown rule refused with NK1171 — a pattern naming a rule its grammar lacks (`s:nmae`) is refused by the checker with NK1171 and a "Did you mean" help, instead of failing as NK1178 when the generated parser is compiled.
Issue: met I1-I13; the probe and the suspected cause (no check on a bare Ref) held.
Owner: none
Comment: #2245 Bare number elements in a grammar pattern (`n:i64`, used by tests/compiler/tests/grammar_stream_counted.nika) are accepted by the backend but not listed in Part II 10.8. The checker now counts i32 i64 u8 u32 u64 f32 f64 as built-ins; the spec should list them or the test should use dec[i64] (no decision yet).
Friction: none
Disk freed: none; cache 1.8G, / 14G free (66% used), no new cache entry over 100 MB
Reviewed: 54c1f3f39dd57cbee1a78863abbd623e64db71d0e7c4b4226e217beab72b2cf5
Pushed: local 5da9b582f1642681251a34860ff22f5101b025af
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-30: auto-accepted (Result/Deviation as written)
