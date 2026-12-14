Result: done
Files: none
Commit: none
Body: The Found's probe `fn main() throws { let mut handles: Vec[TaskHandle[i64]] = []  handles.push(async(detached) fn { 10 }) }` already passes on develop (target/fast/nikaia at HEAD db6811a04: exit 0, no NK1102), as Part I 8.2 says it should. Fixed by the commit "A task handle that a for or a let over a place lends is NK2106 at its join, and a made handle fits a written list of handles (ADR-async-v7 D40)" (Fixes #2913): check_core_call_on_names_fit in check_core_call_on.nika now lets a checker-made TaskHandle (3 args, D40) fit a written TaskHandle[T] by Ty::fits. That commit's test tests/compiler/tests/a_detached_handle_pushed_into_a_written_list_of_handles_fits.nika holds this exact push and pins it (prints 20), so no new test was added and nothing was committed. Close #2914 as fixed under #2913.
Fixes: none
Pushed: none
Tests: nikaia test --project tests/compiler --filter a_detached_handle_pushed_into_a_written_list_of_handles_fits: 1 passed; probe exit 0
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Comment: #2914 Already fixed on develop by the commit "A task handle that a for or a let over a place lends is NK2106 at its join, and a made handle fits a written list of handles (ADR-async-v7 D40)" (Fixes #2913); pinned by tests/compiler/tests/a_detached_handle_pushed_into_a_written_list_of_handles_fits.nika, which holds this exact push. Can be closed.
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-02: accepted, already fixed on develop by the commit for #2913 (ADR-async-v7 D40); pinned by a_detached_handle_pushed_into_a_written_list_of_handles_fits; #2914 closed.
