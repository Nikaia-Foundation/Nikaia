Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: bounds: the marks of the variables a question reads are set where the bound proves
Body: d40334ab3b (#4576) added four unproved indexes to bounds_walk.nika (ledger 116, now 120). `bounding_apart_read` and `bounding_apart_unread` now mark and read through `bounding_read_now` and `bounding_was_read`, which check the number first; the same reads and marks are made. WALK_VERSION 16.8 (y: a kept walk holds). No ledger line raised.
Pushed: local f4a265a197151aead8dcc5d4cbd78eddf25998c6
Tests: scripts/unproved.nika --check current (compiler src index 985); tests/compiler --filter a_question_assumes 1 passed, --filter bounds 68 passed; lower-std at its fixpoint; fmt, clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: a guard written inline in a loop (`if v < 0 || v >= read.len() { continue }` then `read[v]`, in the nested `while` and in a `for` over a map) still drew NK1313; the same guard in a helper function proved
Disk freed: none
Reviewed: 84010397808bc8a0decb485f752e8cd2044592f0ab1281570cc728a6ce9b47e3
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
