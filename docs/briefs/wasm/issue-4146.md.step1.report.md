Result: done
Files: crates/unsafe/byte-window/src/lib.rs crates/unsafe/task-block/src/text.rs crates/unsafe/task-block/src/list.rs crates/unsafe/task-block/src/placed.rs
Commit: byte-window and task-block build on a 32-bit target
Body: byte-window's CLOSED stays 2^62 on x86-64 (its unchecked limit sum); elsewhere it is the top bit, above isize::MAX (the most an allocation holds) on every pointer width, and limit checks each addition apart, so a closed gate still refuses every window. task-block's three size claims are three words of the target (24 bytes on 64-bit, 12 on wasm32). Part of #4146 (ADR-037 D1, ADR-218).
Part: #4146
Reviewed: 5c7a407e7c8b24bac8a43569eff15391c4f6282908e9aa2cc7cf975d848fdbbc
Pushed: local 5a9e7a5c9f8094bea2516eb338dd94fe84ffd891
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
