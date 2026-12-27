Result: partial
Files: crates/nikaia/tests/it/mut_parameter_parts.rs
Commit: tests: the failing-call-between fixture hands back a clone, a part of its own (NK1106)
Body: e3d4df06e3 rightly refuses `E::Add(rebuilt(a), b)` where `rebuilt(x: E) -> E` returns `x`: that lowers to `&E -> &E`, and without `throws` the program was NK1343 before. The fixture now returns `x.clone()`; the NK2108 assertion is unchanged.
Changelog: none
Pushed: local 88c23e3c697adeef36e9603757ea07cedebd52e0
Tests: mut_parameter_parts and range_spelling 19 passed
Gate: green
Reviewed: 46dfe3622dc4cd50afb73b823bb5df99646518f3dbda763aa8438d16b72c9389
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
