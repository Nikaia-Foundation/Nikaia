Result: done
Files: crates/nikaia-std/std.contracts crates/nikaia-std/src/fs.rs tests/compiler/tests/fs_copy_between.nika tests/compiler/tests/fs_copy_between.stdout docs/specification/30-nikaia-tooling.md
Commit: fs::copy_between copies a file from one root into another and keeps its mode (ADR-platform-layer-v1 D7.1)
Part: #2481
Changelog: `fs::copy_between(from, from_root, to, to_root)` copies a file from one root into another, each name resolved under its own root, and keeps its permission bits: the first platform primitive (ADR-platform-layer-v1 D4, D7 item 1; added Rust: `fs::copy_between` in crates/nikaia-std/src/fs.rs, one `std::fs::copy`, listed for #557 / #125 by D6).
Reviewed: 0b410ad82814eb0c1867b0e81c16b696c5b2b4ac9e8396e81b1066b1dce8c18a
Pushed: local 0228476842da60b6bc06a77122e81eb8d7fe2f3b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
