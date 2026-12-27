Result: partial
Files: tests/compiler/tests/known/a_struct_with_a_shared_field_lent_out_of_a_block_is_kept.nika tests/compiler/tests/known/a_struct_with_a_shared_field_lent_out_of_a_block_is_kept.stdout
Commit: Known defect: a struct with a `Shared` field lent out of a block cannot go into the keep
Body: The program lends a struct with a `Shared` field out of an inner block, so the struct goes into the frame's keep. Expected `b` (ADR-037 D6, D7: the atomic count is the floor), actual NK1343: `Shared[i64]` cannot be sent between threads safely, required by `Keep::put`. Cause, traced: `sharing_of` (sharing.nika) is never told what the buffer plans put into a keep, so the field gets the plain count.
Part: #5447
Reviewed: ef3d1b37d49da417d0862f37e6e484e08fb838bb5461842204af119d874ac2e4
Pushed: local c3563e530514d9f3338f02a14f8ee8b9faae296c
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDucKZYQzVaLZRap4Fo
