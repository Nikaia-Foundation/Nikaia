Result: done
Files: crates/nikaia-std/src/compiler/keeps.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/keeps.rs tests/compiler/tests/known/a_call_result_viewing_a_text_parameter_is_stored_where_it_goes.nika tests/compiler/tests/known/a_call_result_viewing_a_text_parameter_is_stored_where_it_goes.stdout tests/compiler/tests/a_call_result_viewing_a_text_parameter_is_stored_where_it_goes.nika tests/compiler/tests/a_call_result_viewing_a_text_parameter_is_stored_where_it_goes.stdout
Commit: keeps: a call result that views a String parameter lends the parameter where the result goes, not keeps it
Body: Probe (issue's, HEAD 45f5dfd88): NK1343 rustc "`s` does not live long enough"; now prints 1. Not only `??`: `all.push(trimmed(s))`, `let r = trimmed(s); all.push(r)`, `w.v = trimmed(s)` and `all.push(wrap(s))` (a struct whose field views s) failed the same way, while `all.push(s.trim())` worked. Cause traced: keeps.nika through_a_view followed an own call's result into its `String` argument, so store3 got `keep s`, s was lowered by value (`s: String`) and the stored view of it outlived the call; a method call's view is never followed there, so the tether pass lends s as `&'a str` tied to the list and the caller puts its text in a keep. through_a_view now leaves out a parameter declared `String`/`str` (not an option, keeps_a_plain_text_parameter), the same lend-and-tether as the method case (ADR-text-representation-v2 D2). Known defect committed first, moved by `nikaia test --known`.
Fixes: #3681
Tests: known test failed on $NIKAIA_OLD (45f5dfd88, NK1343), passes now and was moved; nikaia test --filter keep (229), fallback (54), a_call_result (4), tether (8) all green; cargo clippy --all-targets -D warnings clean; pre-push green incl. expectations (823); second lower-std stable.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A function that stores a call's result viewing its `String` parameter (`all.push(suffix(s) ?? "")`, `w.name = trimmed(s)`) no longer fails in rustc (NK1343): the parameter is lent for as long as where the result goes.
Issue: wrong I7: keeps did keep `s` (store3's contract read `keep s: String`, own.functions["plain"].borrows was published in time); the keep itself was the defect, since a kept text parameter is lowered by value
Friction: commit.nika refuses a report outside the checkout (Error: Outside) without saying why; the step report had to move into docs/briefs/
Disk freed: none (target/nikaia-project-tests 4.2G, 5.6G free on /; no new cache entry over 100 MB checked)
Reviewed: f6f01e5f6a5454b2eea9f33a371d5645145815d4932350f364b7a213afdd091e
Pushed: local 820c0242a85a313eb8a1d11463c467f5752482b6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
