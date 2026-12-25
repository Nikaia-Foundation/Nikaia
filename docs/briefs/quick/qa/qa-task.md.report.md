Result: done
Files: tests/compiler/tests/a_choice_between_lambdas_is_kept.nika
Commit: The choice-between-lambdas test spells its range with an excluded end
Body: range_spelling was red on 84662108be's new test, which wrote `for c in 1..3`; it is now `1..<4`, the same three values.
Pushed: local 7221f8b46d003eb8a7f8f123ebae05b9d7d90287
Tests: range_spelling 6/6; a_choice_between_lambdas_is_kept ok in both settings
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none
Reviewed: 57dcc39c03e92df6b1d0efcb546964ac2264adce0c0cf87579fecf04b8300a18
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
