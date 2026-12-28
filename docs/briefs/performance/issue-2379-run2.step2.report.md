Result: partial
Files: crates/nikaia-compiler/src/comptime_bundle.nika crates/nikaia-compiler/src/emit_entry.nika crates/nikaia-compiler/src/emit_program.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/comptime_bundle.rs crates/nikaia-compiler/src/lowered/emit_entry.rs crates/nikaia-compiler/src/lowered/emit_program.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/ty.nika crates/nikaia-std/src/block.rs crates/nikaia-std/std.contracts crates/nikaia/src/comptime_run.rs crates/nikaia/src/project.rs crates/nikaia/src/run_fast.rs crates/nikaia/tests/it/process_exit.rs crates/unsafe/task-block/src/lib.rs docs/specification/30-nikaia-tooling.md tests/compiler/tests/a_program_that_reads_its_counts_keeps_the_counting_allocator.nika tests/compiler/tests/a_program_that_reads_its_counts_keeps_the_counting_allocator.stdout tests/compiler/tests/a_program_without_child_tasks_sets_a_shared_value_without_end.nika tests/compiler/tests/a_program_without_child_tasks_sets_a_shared_value_without_end.stdout
Commit: A program counts its allocations only where it can start a child task or reads its counts
Part: #2379
Changelog: A program that starts no child task, passes no `admission:` strategy and reads no `std::mem` count runs on plain `Classes`, without counting (ADR-327 D9 as amended); `main`'s `reaches` gains `counts`, and `nikaia run` links a plain bundle for it.
Reviewed: a1a586394dda8303f5e6a00adb85fd348194ba1faaac8e6a8fd6fe0f1a4a15b0
Pushed: local 3065b8f417315dd914b6120e98d33209406bf19a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
