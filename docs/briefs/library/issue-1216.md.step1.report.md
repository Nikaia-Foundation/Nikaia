Result: done
Files: guide/grammars.md tests/compiler/tests/grammar_recover_takes_a_cut_inside_its_rule.nika tests/compiler/tests/grammar_recover_takes_a_cut_inside_its_rule.stdout tests/compiler/tests/grammar_dec_says_why_a_number_does_not_fit.nika tests/compiler/tests/grammar_dec_says_why_a_number_does_not_fit.stdout
Commit: grammar: tests and guide for a cut inside `recover` and the reason of a refused `dec`
Part: #1216
Changelog: Grammars: a commit point `=>` inside the rule that `recover(p, sync)` parses commits within that rule, so an item broken behind it is skipped instead of ending the parse; `dec[T](p)` says why the text is no `T`, such as a number too large.

Reviewed: 85e527ac858062d3eb33fc9e95b0d2d645fae3702305d453787e8e9b86f5a803
Pushed: local 4e37750107cd194ef2f17d92b5871999959ff10d
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
