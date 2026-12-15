Result: done
Files: crates/nikaia-std/src/compiler/lends.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/lends.rs crates/nikaia-std/std.contracts tests/compiler/tests/a_value_written_through_a_pointer_is_kept.nika tests/compiler/tests/a_value_written_through_a_pointer_is_kept.stderr tests/compiler/tests/a_value_written_through_a_pointer_is_kept.stdout
Commit: A value written through a pointer is kept, and the pointer is copied
Body: `p.write(v)` took `p` for kept (NK2302) and `v` for lent (NK1334), so the write then refused `v` as a view (NK1102): `moves()` in lends.nika took `raw::Pointer` and `raw::PointerMut` for moved although std.contracts says they copy, and `raw::PointerMut::write` had no `keeps = ["v"]`. Found building std's map table in Nikaia (#3754), whose insert writes its parameter into a slot.
Part: #3754
Changelog: A parameter written through a raw pointer (`p.write(v)`) is kept, and the pointer handed on is copied, not kept.
Reviewed: 932602ac5f66c2ec9f3a90f9b8564f0f12dbe19c33e82f63b0026f6494ca6dbf
Pushed: local 850ed82176e41c757d51a88174a0a0914c076592
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
