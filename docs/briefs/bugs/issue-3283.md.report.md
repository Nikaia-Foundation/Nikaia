Result: done
Files: crates/nikaia-std/src/compiler/keeps.nika crates/nikaia-std/src/compiler/lowered/keeps.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/parameter_pushed_into_a_local_list_of_views.nika tests/compiler/tests/parameter_pushed_into_a_local_list_of_views.stdout
Commit: A parameter pushed into a local list of views is lent, not kept (no NK1102)
Body: Cause traced: keep_method_arguments (keeps.nika) counted std `push`/`insert` as keeping the argument, so `f`'s contract had `keeps = ["s"]` and a_lent_parameter in check_core_call_on_a_view_given was false. Now a `let` declaring `Vec[ref T]` records the local (KeepsWalk.view_lists, keeps_a_list_of_views), and a lendable parameter pushed or inserted into it is lent (keeps_lent_into_a_list_of_views), as `let t: Vec[ref String] = [s]` already was (keeps_lent_into_declared). Probe `fn f(s: String) -> i64 { let mut v: Vec[ref String] = []; v.push(s); return v.len() as i64 }` printed NK1102, now prints 1. Built text pushed there stays NK1102; a push into a `mut out: Vec[ref String]` parameter keeps its NK1102 (the caller's list, unchanged).
Fixes: #3283
Tests: new parameter_pushed_into_a_local_list_of_views green --both-settings, FAILED on $NIKAIA_OLD (NK1102 x3); tests/compiler --filter views 117 ok, --filter keep 202 ok; it text_tiers:: 56 ok; lower-std fixpoint stable (only keeps.rs moved)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `String` parameter pushed or inserted into a local `Vec[ref String]` is lent there, no NK1102 (ADR-views-v4 D2).
Issue: complete
Friction: none
Disk freed: none (project-tests cache 1.2G, disk 5.4G free, no new entry over 100 MB)
Reviewed: 321dd6c2dc71f8467abd91eaf0fc09208d22a4cfabdbfbbc0be11d0e4137e154
Pushed: local f971ec589ba8ce13f98625997880b04a61d5a30a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
