Result: done
Files: benches/perf.baseline tests/compiler/tests/a_refuted_guess_answers_the_next_one.stdout tests/compiler/tests/a_traced_walk_is_adopted_and_loses_no_proof.stdout
Commit: tests: two walk counts and check.drive's output digest after the batch's two bounds changes
Body: Since 2861f2727b a check at `warn` walks once less (ADR-prover-loops-v1 D14): 621 of 1169 guesses, 2 traces (the 4 counted the second walk's). check.drive's output differs only by b6a4910dbe's reasons after `ADR-prover-found-facts-v1 D11`; only the digest moves, no count.
Pushed: local ec075dbbd9639fafcfadda429ccfa1a265d9e184
Gate: green
Reviewed: fc0f976a5eadeef4f5438dab71632d25a4c7fa274b7c2d670150eeb969e9ccd5
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuncSFJP7sWdeUEALv
