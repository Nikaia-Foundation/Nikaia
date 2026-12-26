Result: blocked
Files: none
Commit: none
Body: nothing built or committed; lowering checked on the current binary: `let mut slots: Vec[Slot] = []` + `slots.resize(65536, Slot { a: 0, b: 0 })` lowers to `nikaia_std::block::list(Place::Block)` + `resize`, and `[Slot { a: 0, b: 0 }; 1000]` lowers to `vec![Slot { a: 0, b: 0 }; 1000]` (from_elem); benches/brc/fast-unsafe.nika's table is the resize form (`fn table`), not `vec[v; n]`
Pushed: none
Tests: none run (nothing changed)
Gate: green
Deviation: none
Found: Step 2 has the emitter write a call to an `unsafe` `List::zeroed`, but ADR-218 D4 lets emitted code hold `unsafe` only around foreign calls and `nikaia_std::proven` operations, and ADR-378 D2/D3 lets it hold `unsafe` only around a proven operation, when the switches are on, listed in D3's test; `nikaia_std::proven` is the `proven-index` crate, which does not depend on `task-block`'s `List`. Probe: `struct Slot { a: u64, b: i64 }` / `let t = [Slot { a: 0, b: 0 }; 1000]` lowers today (`nikaia lower p.nika`) to `let t = vec![Slot { a: 0, b: 0 }; 1000];`, and the only `unsafe` in the file is `unsafe { nikaia_std::proven::add::<i64>(..) }`. No decision yet on whether "every field a literal zero" is a proved operation under ADR-378 (a `proven::` entry, only when the switches are on), on which crate holds it (proven-index taking an allocator hook, or task-block reached through `proven`), or on a safe route instead (an `AllZero` trait sealed in task-block: primitives only, so user structs such as brc's `Slot` would need an `unsafe impl` in emitted code)
Found: Step 3's premise does not hold: in crates/unsafe/task-block/src/lib.rs, `segment()` takes a segment from the thread's `SPARE`s (another task's memory, already written) or from `System.alloc(MEMORY)` (malloc of 64 KiB with page alignment, which may hand back reused heap memory), and `Block::whole` takes `System.alloc(run_layout(..))`. So no page of a block is known to be zero, and with `System.alloc_zeroed` at page alignment Rust's std does an aligned alloc plus `write_bytes`, which is the same memset. Skipping the zeroing in a block needs segments from `mmap` (a `libc` dependency task-block lacks) or some other zero source. No decision yet: until then, a zeroed cut in a block can only be the default `allocate` plus `write_bytes`
Needs: supervisor decision
Changelog: none
Issue: broke I6: the issue orders an `unsafe` call written by the emitter, a kind of `unsafe` ADR-218 D4 and ADR-378 D2/D3 do not admit, and it neither cites nor proposes a decision for it; broke I4a: step 3 says a block's untouched memory is zero pages from the operating system, but `segment()`/`Block::whole` in task-block/src/lib.rs use `System.alloc` (malloc) or reused spares; broke I11: the issue names neither `crates/unsafe/task-block/README.md` (ADR-218 lists every `unsafe` there) nor the emitter files; the site to change is `emit_stmt.nika`'s resize fusion as well as `emit_core_places.nika` `emit_core_list_repeat`, since the bench uses `[]` + `resize`, not `vec[v; n]`
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.8G; / 7.5G free of 252G; no cache entries created)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #2179, #2180
