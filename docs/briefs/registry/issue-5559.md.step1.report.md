Result: partial
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/text_tiers.rs tests/compiler/tests/a_view_and_text_of_its_own_leave_in_one_tuple.nika tests/compiler/tests/a_view_and_text_of_its_own_leave_in_one_tuple.stdout tests/compiler/tests/a_view_and_text_of_its_own_leave_in_one_tuple.stderr
Commit: A tuple of a view and a call's own text is handed back again
Body: `flow_value` marked a tuple's part or a list's element as never both kinds for any call that hands back text of its own, so `return (arg.trim(), arg.clone())` was refused with NK1104. It now asks `a_dropped_side`, as the sides of a choice are asked: only a view of dropped text is marked, text moved in whole is not (ADR-text-representation-v2 D14). `a_dropped_side` also looks through a field and a `?`.
Part: #5559
Gate: green
Changelog: A tuple with one part a view of a parameter and one part text of its own, `return (arg.trim(), arg.clone())`, is handed back again; each part leaves as the kind it is.
Reviewed: 37d9bf75a100254f046c433e6e534218fcd51bba9c74b26e163084bf365681bb
Pushed: local 89727193e03fc4231495555b1236284fc2c38619
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
