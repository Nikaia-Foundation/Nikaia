Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/catch_beside_static_text_call.nika tests/compiler/tests/catch_beside_static_text_call.stdout
Commit: A catch whose handler calls a function handing back static text keeps that result owned beside a guarded String
Body: Probe `use std::fs` + `fn named(n: i64) -> String { return "x" }` + `let t = fs::read_to_string("a", fs::scratch()) catch { named(1) }; println(t)` gave NK1343 (rustc: match arms have incompatible types) and now prints `x` (Part I 7.1: the handler's value is the catch's, of the guarded type). Cause traced: text_tiers.nika `tier_expr` joined a TryCatch's kinds but, unlike `if` and `??`, never ran `beside_its_own`/`kept_unseen`, so `named` was tiered to `-> &'static str` beside the owned `Text`; `still_sources` lacked TryCatch too. Both added (ADR-282 D29). Same defect for a user `-> String throws` function guarded, also pinned.
Fixes: #2220
Pushed: local 2bbaf259e342e599c34b2a43902b224f81e24112
Tests: new catch_beside_static_text_call failed on $NIKAIA_OLD (NK1343, rustc failed) and passes; tests/compiler --both-settings --filter catch 16/16, static 5/5, fallback 30/30; lower-std fixpoint stable (only text_tiers.rs, lowered.rs changed); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `catch` whose handler calls a function returning static text now compiles: the result stays owned beside the guarded `String` (#2220).
Issue: wrong I7: read_to_string's block::Text is not the cause; any guarded owned String beside a handler call of a static-text function failed, because text_tiers.nika tier_expr did not join a catch's arms as it does an if's
Owner: none
Comment: none
Friction: none
Disk freed: none (cache target/nikaia-project-tests 725M, 12G free, no new entry over 100 MB)
Reviewed: a247a1aa131ea4630b424ef14fe055bf8f82f84cb857d1118e8acfe7f00737d5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
