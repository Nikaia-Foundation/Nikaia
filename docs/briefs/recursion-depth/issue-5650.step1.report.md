Result: partial
Files: tests/compiler/tests/known/code_that_cannot_fail_places.nika tests/compiler/tests/known/code_that_cannot_fail_places.stdout
Commit: known defect: a call through code whose type cannot fail draws NK2605
Body: The probe of #5650 and the same defect without a trait: a `pub` function's parameter, one of a function used as a value, a published field, and a field given a call's result.
Part: #5650
Tests: still failing by the unfixed compiler, which prints five NK2605
Gate: green
Reviewed: 390b60d4dc3fb74835d0c231a25311801f32bad805196b8a972e03be24761989
Pushed: local 5d4fddeffb0c5650b33bb4f8402a29986a63c08d
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtCfjdQ7ryV9M7YSUa
