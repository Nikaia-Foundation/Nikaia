Result: done
Files: tools/bench-history.nika tests/compiler/tests/bench_history_page.nika tests/compiler/tests/bench_history_page.stdout
Commit: tools/bench-history page: a solver panel, ours over z3 and cvc5 per logic, wrong answers ringed, and a solver table
Part: #3293
Changelog: The daily benchmark chart gains a solver panel (ours ÷ z3 dashed, ours ÷ cvc5 solid, per SMT-LIB logic, 1/16 to 4, a wrong answer as a red ring) and the table a solver section with the medians, the two ratios and the wrong answers in bold; `page --solvers TEXT` names their versions.
Reviewed: 0186edf5517b9b6608995bd5854977182d242ef7ddc32a287e47cf5e0122e5f4
Pushed: local ba9bd1684cb3de360272e5ee61db46b08e8cb2d8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
