Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/iterator_a_generic_declared_type_walks.nika tests/compiler/tests/iterator_a_generic_declared_type_walks.stdout
Commit: A generic type with impl Iterator walks as a Seq of its next's item with the receiver's arguments (ADR-iterator-v2 D2)
Changelog: A generic type with `impl Iterator` walks in a `for`, collects and takes chains: its element is `next`'s result with the receiver's type arguments (ADR-iterator-v2 D2); before, only a type without parameters was a sequence, and `collect()` was NK1245, a `for` NK1343.
Part: #3700
Reviewed: 2b32768857a05415305e79015301b2cab346e0160adae701ff08958bc9e03f36
Pushed: local 31d58fd7817b78fe0904ca0409273b1bf54046d8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
