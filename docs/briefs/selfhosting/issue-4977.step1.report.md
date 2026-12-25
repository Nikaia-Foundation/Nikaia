Result: partial
Files: tests/compiler/tests/known/a_grammar_beside_its_caller_is_entered_with_bytes.nika tests/compiler/tests/known/a_grammar_beside_its_caller_is_entered_with_bytes.stdout tests/compiler/src/bytes_grammar_beside.nika tests/compiler/src/bytes_grammar_beside_caller.nika tests/compiler/nikaia.contracts tests/compiler/nikaia.derived tests/compiler/nikaia.lock
Commit: Known defect: a grammar entered with Bytes from another file is checked as over text
Body: Pins #4977: `here` and `span(p)` of a grammar entered with a `Bytes` from another file of the package are a `text::Pos` and a `text::Match` instead of a `u32` and a `text::Span` (ADR-text-positions-v3 D7).
Part: #4977
Tests: the known defect fails on 656978fa41
Gate: green
Reviewed: 69bd991c079aeee487cf0389ed4a3797195add8c0dd3083418c44d9503b38f6f
Pushed: local a22908b343bfe2ecf291df13b2030c4f4493bc1d
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
