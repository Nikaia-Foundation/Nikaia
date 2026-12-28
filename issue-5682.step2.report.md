Result: partial
Files: tests/compiler/tests/known/a_list_lent_mut_keeps_what_is_known_of_its_elements.nika tests/compiler/tests/known/a_list_lent_mut_keeps_what_is_known_of_its_elements.bounds tests/compiler/tests/known/a_list_lent_mut_keeps_what_is_known_of_its_elements.stdout
Commit: Known defect: a list lent `mut` loses what the prover knows of its elements
Part: #5682
Pushed: local d0113e4be5bf35edf8acf0d9f532088c2cf116c2
Tests: fails on the unfixed compiler (12 of 22 indexes proved in the prover's table, expected 20)
Gate: green
Changelog: none
Issue: complete
Reviewed: 6642c166d1ded087cfa8f6542dde128fb292cf38235bc44e94fb2d5ba00cca92
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Pf4981GzyDtY1XA
