Result: partial
Files: tests/compiler/tests/known/a_sync_function_calls_code_read_out_of_a_value.nika tests/compiler/tests/known/a_sync_function_calls_code_read_out_of_a_value.stdout
Commit: known defect: a sync function that calls code read out of a value is refused with NK2202
Body: The probe of #5660 with its neighbours: code from a list, a map, a field, a variant's part, a tuple's part, a call's result and a lambda's parameter, and a call of a function without `sync` that does the same.
Part: #5660
Tests: every function of it draws NK2202 at HEAD
Gate: green
Reviewed: d655bba46dda739415fb70fcbc7b11894b9f5feb0491fe48255ac675658d128a
Pushed: local 8eee99061c5541da7e4c69083b2efa7a348872ef
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtCfjdQ7ryV9M7YSUa
