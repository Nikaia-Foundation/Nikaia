Result: done
Files: crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/emit_core_reads.nika crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered/emit_core_reads.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_pausing_step_on_a_range_builds_without_a_warning.nika tests/compiler/tests/a_pausing_step_on_a_range_builds_without_a_warning.stdout
Commit: A pausing seq step writes its range or operator receiver bare as the first argument
Body: emit_core_receiver_as_argument writes then/then_filter's first argument without the postfix base's parentheses (rustc unused_parens); in the same run, two defects of the area fixed as own commits: a range literal's filter lambda now gets |&x| (check_core_method, open items of an Expr::Range), and a pausing lambda in an f-string hole makes its function async (foreign.nika expression_blocks walks holes_of).
Fixes: #2103
Tests: the three new tests/compiler/tests programs fail on the unfixed binary 48db575ed (unused_parens warning; rustc mismatched types &i64 vs i64; await outside async fn) and pass --both-settings; it filters filter 6, paus 19, lambda 67, lock 39, interpol 1, sync 130, range 11 ok; lower-std fixpoint clean; fmt, clippy, pre-push green; lowered/logic/lowered.rs and logic/lowered/sv_elim.rs change in the tree from another agent's logic source, not committed
Gate: green
Deviation: none
Changelog: Fixed: a pausing `map`/`filter` on a range or an operator expression builds without rustc's "unnecessary parentheses" warning.
Issue: complete; the I7 cause (emit_core_postfix_base parenthesising Range/Binary through emit_core_receiver in argument position) held under the trace
Reviewed: 7c0e730424ef9e27536ca1e4281654a5bc07189fd49f32b9c7362101dce230f4
Pushed: local 0cdb02698037b35d58eb1fc2af864507c488c153
Found: none
Needs: none
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 560M, / 17G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
