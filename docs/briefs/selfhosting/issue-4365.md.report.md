Result: done
Files: crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_lambda_hands_back_a_field_of_a_lent_item_as_a_view.nika tests/compiler/tests/known/a_lambda_hands_back_a_field_of_a_lent_item_as_a_view.stdout tests/compiler/tests/a_lambda_hands_back_a_field_of_a_lent_item_as_a_view.nika tests/compiler/tests/a_lambda_hands_back_a_field_of_a_lent_item_as_a_view.stdout
Commit: A closure hands back a view of a field of the item it is lent where the let's written type asks for views
Body: When a `let`'s written type is `Vec`/`Array`/`Seq` of a view (`Vec[ref P]`) and its value is a method chain, the closures of that chain may hand back a field or index of a lent parameter (one whose scope frame is the lambda's own or outer and is lent there) as a view: the checker records a lent read (`&u.p` in Rust) and types the lambda's result `ref P` instead of drawing NK1131, so `collect` gives `Vec[ref P]` (supervisor decision on #4365). Without such a written type NK1131 stands. Text is left out (ADR-text-representation-v2 D2: `ref String` is the C pointer only). Step 1 (5bba7a03) committed the known test; `nikaia test --known` moved it into tests/.
Fixes: #4365
Tests: known test fails on the unfixed compiler (5bba7a03, 3x NK1103 + 3x NK1131) and passes now (--both-settings); filters lambda (102), collect (34), a_view_list_lent, a_built_text_into_an_array, a_grown_lent, let_lent_field, door_field, keep_parameter_refuses, an_element_of_a_lent_list, a_tuple_a_lending, a_view_handed_back: all pass; probes: issue probe prints a b, `fn(u) { u.p }` without written type keeps NK1131
Gate: green
Deviation: none
Found: identity map over a list of views lowers to `&&U`: `let mut us: Vec[U] = []; us.push(make("a")); let all: Vec[ref U] = us.iter().collect(); let ps: Vec[ref U] = all.iter().map(fn(u) { return u }).collect()` (struct U { p: P, k: i64 }, struct P { name: String }) gives NK1343 "Expected struct `List<&U>` found struct `List<&&U>`" on HEAD and on the binary before #4365's fix; should print as `us` (checker accepted it); cause unknown, suspected the lambda-return emit of an already-view parameter in emit_core_leaves.nika
Needs: none
Changelog: A closure may hand back a view of a field of what its parameter views where the written type asks for views: `let ps: Vec[ref P] = all.iter().map(fn(u) { u.p }).collect()` compiles (#4365).
Issue: ok
Owner: none
Comment: none
Friction: `nikaia fmt` in write mode on check_core_leaves.nika rewrites old pre-#2976 hunks that are not the run's, so only --check on a scratch copy is usable there
Disk freed: none (cache 3.8G, 15G free on /, no new entry over 100 MB)
Reviewed: 44b03679e79a5152d602d893a01736de4bf9764c96308fc84ee759bfd2d2f18d
Pushed: local 6de7e40c39cc6a5abd36e5ebd28113e181a02bf8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
