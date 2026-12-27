Result: partial
Files: crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs
Commit: `contains` on a list of paths takes text again
Body: `list.contains("a/b1")` on a `Vec[fs::Path]` was NK1343 since "`contains` on a list finds a value held another way than the elements" (#5105, this lane only): check_core_ops_contained_parts took text beside a path for a view beside a value. Text asked there is made a path at the call (ADR-319 D9), so it is left out. tests/compiler's text_looks_up_a_path_key was red and pins it.
Part: #5105
Tests: text_looks_up_a_path_key failed on the before binary (NK1343); green now with the filters path and contains, both settings; lower-std fixpoint, pre-push
Gate: green
Changelog: none
Reviewed: ebb33f83f1cf1257c768f8b48fd341b55c293d8a75e58da8bf6fe823d90bc973
Pushed: local 12ed25f9d08af6c59b991dc270dbf970f48ffdb5
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
