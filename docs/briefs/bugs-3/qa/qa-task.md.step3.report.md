Result: done
Files: tests/compiler/tests/the_compiler_dumps_its_questions_as_smtlib.nika tests/compiler/tests/the_compiler_dumps_its_questions_as_smtlib.stdout
Commit: tests: the SMT-LIB dump shows a step question that still reaches the solver
Body: The `n + 1` claim is settled before the solver now and is not dumped (ADR-prover-graph-v1 D6); a merge had also kept the other side's stale recording. The step is `a + b`, whose overflow question no solver answers.
Gate: green
Reviewed: 5872ac9d24c92c8471c0ce189bfe73ef9f780d3d3a2681a0a15eb60dc2d15d1d
Pushed: local d5e492459a35062888099599e94efb0924b19fd8
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
