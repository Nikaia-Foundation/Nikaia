1. **What cost the most turns:** setting up a callgrind build of binary-trees matching Rust #5's flags (x86-64-v3, overflow checks off, opt-level 3), plus reading the disassembly. That showed v1 still kept a call frame in `Boxed::at`, which needed a second round (`#[inline(always)]`).
2. **What I looked up that the brief could have handed me:**
   - ADR-327 D18, the turn region. It already halved the issue's figure.
   - The task-block crate is its own workspace, excluded from the root `Cargo.toml`, so its tests, clippy and fmt run inside that directory.
   - Where game-bench's Rust #5 binary lives (`target/game-bench/rust-x86-64-v3-off`).
3. **Checks run, and which were wasted:**
   - Run: the task-block crate's `cargo test`, clippy and fmt; the `tests/compiler` filters for turns and blocks; `cargo build --profile fast`; `pre-push`; callgrind on base, v1, v2 and Rust.
   - Wasted: none clearly, though the v1 measurement only showed the frame was still there.
4. **One change that would save the most:** an issue in the performance lane should state its figure's commit and date, and the builder should re-count first. The 144.4 figure was stale before this run began.
5. **What the issue lacked:**
   - `wrong I7`: the issue's 144.4 Ir a node and its split predate D18 (7f656dca8, 2026-12-10). At babd329c0 the base was 76.4, and the turn trees' drops are elided.
   - `knowledge: Core | crates/unsafe/task-block is excluded from the root workspace; its cargo test, clippy and fmt run in its own directory.`
6. **Traps for the next builder:**
   - `Fact: Core | An #[inline] fast path that can call a path that unwinds (full()) still keeps a frame and spills the value until the slow path is #[cold] #[inline(never)] and the caller is #[inline(always)].`
   - `Fact: Core | The brief caps the report at 15 lines, but its fields plus Attribution and the trailer lines already need about 20.` My report ran to about 20 lines.
7. **For the next builder in this area:**
   - `Fact: Performance | binary-trees depth 16 (14,985,898 nodes), callgrind Ir, x86-64-v3, overflow-checks off: Nikaia 1,145,070,299 at babd329c0 → 837,776,164 at ce01907d (55.9 a node); Rust #5 648,583,222 (43.3), 2026-12-13.`
   - `Fact: Performance | Key files: crates/unsafe/task-block/src/lib.rs (Block::take/bump and their _quick paths, Where::quick, give_chained) and boxed.rs (Boxed::at); next candidates are a one-entry cache in give_chained (about 70 Ir a call) and batching the ADR-400 tally.`

A correction: the Comment I sent for #3560 splits the remaining 12.6 Ir a node into tally, `turn_last`/`turn_bytes`, thread-local and frame parts. Those figures are estimates read from the disassembly, not measured one by one, and should be checked before anyone relies on them.
