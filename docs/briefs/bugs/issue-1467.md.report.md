Result: done
Files: crates/nikaia-std/src/compiler/check_kinds.nika crates/nikaia-std/src/compiler/lowered/check_kinds.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_bare_variant_in_a_list_pattern_is_refused.nika tests/compiler/tests/a_bare_variant_in_a_list_pattern_is_refused.stderr
Commit: checker: a variant without its enum inside a list pattern, `[Op(t)]`, is refused (NK1117), not left to rustc
Body: The issue's probe (`match c { Op(t) => .., Nop => .. }`) already gives NK1117 on develop since the fix for #2033 ("checker: refuse a match pattern `name(…)` whose one-word name nothing declares (NK1117)", `a_pattern_naming_nothing`); it also passed for or, guard, tuple, nested struct, T? and nested-match shapes. Only a list pattern still reached rustc: `let cmds = [Cmd::Op(3)]; match cmds { [Op(t)] => t, else => 0 }` gave NK1343 "cannot find tuple struct or tuple variant `Op`". Fix in check_kinds.nika: `kind_an_undeclared_call` walks `MatchPattern::List` parts, and the new `kind_a_certain_subject` counts a Vec/Array/List of a certain element type as certain (a list of kinds still keeps ADR-330 D4's `Maybe(A)`).
Fixes: #1467
Pushed: local 85bd1fb131675e84f5c4edfd1ab61ca7814384d7
Tests: new tests/compiler/tests/a_bare_variant_in_a_list_pattern_is_refused (.stderr) failed on the unfixed binary (NK1343, rustc failed) and passes now; a_call_pattern_nothing_declares_is_refused, some_lowercase_beside_none/null_is_refused and the 3 tests/compiler programs with list-pattern arms pass; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: The issue asked for NK1252; NK1117 is reported instead, since NK1252 is for an enum written by its type's name (`Cmd(t)`, ADR-347 D3) and still fires for that shape, while `Op` names a variant nothing declares at the top level, which #2033 settled as NK1117
Found: none
Needs: none
Changelog: A variant written without its enum inside a list pattern, `[Op(t)]`, is refused with NK1117 instead of failing in rustc (NK1343).
Issue: wrong I3: the probe's shape was already refused on develop (NK1117 since the fix for #2033), and NK1252 is the wrong code for it (ADR-347 D3 gives NK1252 to an enum's type name alone, not to a variant)
Owner: none
Comment: none
Friction: none
Disk freed: none (cache target/nikaia-project-tests 485M, / 22G free, no new entry over 100 MB)
Reviewed: ed69c2f94fea6c3b3d8ca9a8687f60c7d176f33336918067998294f9384564c7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
