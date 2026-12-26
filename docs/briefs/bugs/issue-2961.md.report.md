Result: done
Files: crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/buffers.rs tests/compiler/tests/a_view_of_joined_text_is_kept.nika tests/compiler/tests/a_view_of_joined_text_is_kept.stdout
Commit: A let bound to the text join makes of a list whose type is written is this frame's buffer
Body: Cause traced: buffers.nika text_by_every_method judged every method named `join` (std's `Vec::join`, `Seq::join`, `fs::Root::join`, `fs::Path::join`, `TaskHandle::join`), and the ones that hand back no text made it answer null, so `let t = xs.join(", "); return t.trim()` never made `t` a buffer of the frame and rustc refused the lowered `t.trim()` (NK1343 "cannot return value referencing local variable `t`"). Now a receiver that is a local with a written type (`receiver_written_type`, via `written_type_of`) narrows the candidates to that type's methods (`methods_of`: `Vec::join`, or a key ending in `::Vec::join`); when no candidate is of that type, every one by the name is judged, as before. Probe `fn first(xs: Vec[String]) -> String { let t = xs.join(", "); return t.trim() }` + `fn main() throws { println(first(["a ", "b "])) }`: before NK1343, now prints `a , b`. Shapes fixed: a parameter `Vec[String]`, a `ref Vec[String]` parameter, a typed local.
Fixes: #2961
Tests: new tests/compiler/tests/a_view_of_joined_text_is_kept.nika failed on the unfixed binary (3x NK1343), green after the fix; `nikaia test --both-settings --filter a_view_of` 35 passed; lower-std fixpoint holds (second build and lower-std leave buffers.rs and lowered.rs byte-identical); clippy -p nikaia-std --features compiler clean; pre-push green
Gate: green
Deviation: none
Found: `let xs = [" x", "y "]; let t = xs.join("+"); return t.trim()` (an untyped local, in `fn first() -> String`, `fn main() throws { println(first()) }`) and `struct L { parts: Vec[String] }` with `fn first(l: L) -> String { let t = l.parts.join("+"); return t.trim() }` still give NK1343 "Rustc output: cannot return value referencing local variable `t`" on a binary built from HEAD plus the fix for #2961; they should print `x+y`, like the typed receiver now does. Cause traced: buffers.nika text_by_every_method narrows `join` only by a receiver's written type, and BufferAsk carries no checker facts (crates/nikaia/src/contracts/keep.rs buffer_plans_indexed builds it from the parse alone, so facts.method_callees is not there); a fix hands the resolved method key per receiver node into BufferAsk.
Needs: none
Changelog: A view of the text `join` makes of a list whose type is written (`let t = xs.join(", "); return t.trim()`) can now be returned: before, Rust refused the program (NK1343).
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 2.2G, / 7.8G free, no new cache entry over 100 MB)
Reviewed: 37a8a5924fcd27537a74c761bf3d5491a90a7ab0b84d198c32cc5b9acdb60233
Pushed: local 14f60e695e0a746fc65f3781507d7c332e22de77
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
