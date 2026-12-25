Result: done
Files: crates/nikaia-std/src/compiler/emit_below.nika crates/nikaia-std/src/compiler/lowered/emit_below.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_catch_beside_a_call_of_a_tuple_of_both_kinds_of_text_makes_it_owned.nika tests/compiler/tests/a_catch_beside_a_call_of_a_tuple_of_both_kinds_of_text_makes_it_owned.stdout
Commit: A catch beside a call whose result is a tuple of both kinds of text makes each part owned
Body: Probe `let fallback = failing() catch { ("x", "y") }` over `fn failing() -> (String, String) throws { return (load("a"), load("c")) }` gave NK1343 (match arms (EitherText, EitherText) vs (Text, Text)) on 44458a8c9; now prints `x` (Part I 7.1). Cause traced to emit_below.nika `either_catch_parts`: it split only a tuple literal into parts, and `either_result` knows only a single mixed `String` result, so a call with a tuple result got `Ok(value) => value` with no per-part `.into()`. New `either_catch_tuple` reads the own call's tuple ret_type parts (`either`), also through a name a guarded block's `let` binds; the emitter then writes `Ok((p0, p1)) => (p0.into(), p1.into())` as #2989 does for a tuple literal.
Fixes: #3379
Tests: new a_catch_beside_a_call_of_a_tuple_of_both_kinds_of_text_makes_it_owned (3 shapes: call, tuple with i64 part, block-bound name) failed on the unfixed binary with NK1343 at all three sites, passes --both-settings; --filter a_catch_ 24 passed; lower-std fixpoint stable; clippy --all-targets -D warnings clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `catch` whose fallback is a tuple beside a call returning a tuple of both kinds of text builds (#3379)
Issue: wrong I7: the cause is not text_tiers.nika `tier_expr`'s TryCatch arm (the tiers already make the handler's text owned) but emit_below.nika `either_catch_parts`, which split only a tuple literal, not a call's tuple result
Friction: none
Disk freed: none (cache 1.9G, disk 7.9G free, no new entries over 100 MB)
Reviewed: 49f48d37dc3088c0d7916b4326462975aa8747767124564f3c38a1d200a48955
Pushed: local 84f13f00ed6c83d6f2578252548f7977a34c6a36
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
