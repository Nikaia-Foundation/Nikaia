Result: done
Files: crates/nikaia-std/src/compiler/emit_below.nika crates/nikaia-std/src/compiler/emit_core_flow.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_below.rs crates/nikaia-std/src/compiler/lowered/emit_core_flow.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_catch_beside_text_of_both_kinds_makes_it_owned.nika tests/compiler/tests/a_catch_beside_text_of_both_kinds_makes_it_owned.stdout
Commit: A catch beside a fallback of owned text makes the guarded text owned
Body: emit_core_try_catch writes Ok(value) => value.into() (a tuple: .into() on each part of both kinds) when the guarded call, task or group (through its let-bound tasks) returns EitherText; the fallback arm's owned Text no longer clashes (ADR-async-v7 D22). Before it, 39c524af bounds 'r: 'a for a parameter handed back and stored into another, which the new emitter code needed.
Fixes: #2989
Tests: a_catch_beside_text_of_both_kinds_makes_it_owned and a_parameter_handed_back_and_stored_into_another_outlives_it pass --both-settings, both fail on the unfixed binary with NK1343; tests/compiler --filter catch 43 passed; lower-std fixpoint holds
Gate: green
Deviation: none
Found: a catch on a group of a String task and an i64 task is refused: `fn load(name: String) -> String throws` (returns name or name + "!"), `fn count(name: String) -> i64 throws`; `let zero: i64 = 0; let m = async { (async load("long"), async count("a")) } catch { ("x", zero) }` gives NK1103 "This `catch` hands back a `(String, i64)` whose parts are views, but the value it guards is a `(String, i64)` whose parts are their own"; with `("x", 0)` NK1103 "...a `(String, ?)` whose parts are views..."; both should print "long 1" (ADR-async-v7 D22, same as the ("x", "y") fallback over two String tasks, which works); cause suspected in the checker's catch view check (check_core_flow.nika), unknown which function
Needs: none
Changelog: A `catch` whose guarded call or task tuple returns text of both kinds beside an owned-text fallback compiles; it was NK1343 (#2989).
Issue: wrong I7: the cause is the general catch emitter (emit_core_try_catch's Ok arm): a plain `load("a") catch { "x" }` fails too, not only the async-group emitter; the issue's probe passes when load returns only owned text
Owner: none
Friction: scripts/probe.nika refuses a scratch path, so I ran nikaia run in the scratch directory
Disk freed: none, cache 2.4G, disk 6.9G free, no new entry over 100 MB
Reviewed: dabe19de3dc23fedeba13da77cedfb263c621ca61d03e44d874eeba8a965fcf0
Pushed: local f1b8be2c72067bf9eb79a078344a6a3bc817dd45
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
