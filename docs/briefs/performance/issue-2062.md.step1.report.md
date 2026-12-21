Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_for_over_a_call_handing_back_a_view_reads_numbers.nika tests/compiler/tests/a_for_over_a_call_handing_back_a_view_reads_numbers.stdout
Commit: checker: a for over a call that hands back a view binds each number
Part: #2062
Changelog: A `for` over a method call returning `ref Vec[i64]` binds each number instead of handing rustc a reference (NK1343).
Reviewed: 006bd022af0261ec4c10fc1bd907edf51c42f57a74355245a39abedaee8a3f8c
Pushed: local 95103cfb4cc9e7e8fd3da683864db39a74a18b6a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
