Result: done
Files: crates/nikaia-std/src/index.rs tests/compiler/tests/a_shared_is_indexed_like_its_value.nika tests/compiler/tests/a_shared_is_indexed_like_its_value.stdout
Commit: A Shared is read at an index like the value it hands out
Body: `fn main() throws { let s: Shared[Vec[i64]] = Shared([7, 8]); println(f"{s[1]}") }` gave NK1343 "`Shared[List<i64>]: Get<{integer}>` is not satisfied" on HEAD 10916a91d and now prints 8 (Part I 6.2: a Shared hands out its value read-only; the checker accepts `s[1]`). Cause, traced from the probe's lowered Rust: a Shared lowers to `std::rc::Rc<T>` (`std::sync::Arc<T>` where a task crosses with it), and the emitter writes `nikaia_std::index::get(&s, 1)` for any base, as it does for `&T`/`&mut T`, which `Get` in crates/nikaia-std/src/index.rs already reads through. `Get` had no impl for Rc or Arc. Fix: two impls there that read through the handle, like the `&mut T` one. The same cause and fix cover a `ref Shared` parameter, a read of a read, a cut `s[1..<3]`, a `Shared[HashMap]` key read, a struct field and a crossing (Arc) handle; all six are pinned in the new test. Rust added (#557 / #125): 2 trait impls in the std runtime, 39 lines, since a trait impl on a host type cannot be written in Nikaia.
Fixes: #2965
Pushed: local 320f628fb68b979d37a6be9f59ba69d7c63df351
Tests: new tests/compiler/tests/a_shared_is_indexed_like_its_value (both settings) green; it failed with HEAD's index.rs (NK1343, rustc failed); cargo build fast, cargo fmt --all, clippy --all-targets -D warnings, cargo test -p nikaia-std --lib index:: (0 tests) and pre-push all green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `Shared[T]` of a list or map can be indexed and cut directly (`s[1]`, `s[1..<3]`, `s["k"]`); this used to fail in rustc with NK1343.
Issue: wrong I7: the suspected emit_core_reads.nika index read is right to write `get(&s, 1)`; the gap was std's `Get` trait, with no impl for the `Rc`/`Arc` that Shared lowers to
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.2G, / 6.9G free, no new cache entry over 100 MB)
Reviewed: 98f473d6570aa15b3803c1764f3101c47ac22c984c8532aad68afc4aae1cdc4a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
