1. **Most time:** two 400 s Kani runs of the bare probe with step 1 built, both killed. A 20-line native check of `task_block::held()` would have shown first that the probe never touches a segment.
2. **Looked up:** how `raw_alloc` sends memory to `Global` when no block is in place; whether Kani honours `#[global_allocator]` (it does not); whether generated harnesses enter a block (they do not, they only call `kani_thread_start`); where the table's allocation size comes from (`table_of`, `buckets_for`).
3. **Checks run:** `cargo kani --only-codegen` on task-block (useful); the global-allocator crate (useful); the native `held()` test (decisive); the two killed 400 s runs (mostly wasted); the run with field sensitivity at 128 (decisive, 27 s).
4. **One change:** the brief should require a cheap native check that the probe actually reaches the code the fix changes, before building the fix.
5. **What the issue lacked:**
   - `wrong I7`: the issue says task-block's carving makes the table reads not fold, but the bare probe allocates no segment; its 96-byte table object, from `Global`, is over CBMC's 64-element limit.
   - `broke I7`: the cause was not marked `suspected` and named no settling check.
   - `knowledge: Probes | under cargo kani, every __rust_alloc is CBMC's malloc, even with a #[global_allocator], so only memory cut from task-block with a block in place is carved.`
6. Traps the next builder will meet:
   - Fact: Probes | A Kani harness from `emit_kani_harness` enters no task block, so `place::Block` allocations go to `Global`, one CBMC object each, and task-block's segment carving is never reached.
   - Fact: Probes | `cargo kani --output-format terse` prints no unwinding lines, so a killed run gives no hint where it was.
7. For the next builder in this area:
   - Fact: Kani | The map table's object for `map_table_with_capacity::<(i64,i64), Block>(1)` is 96 bytes (6 slots of 16, `runtime/table.nika` `table_of`), over CBMC's 64-element field-sensitivity limit.
   - Fact: Kani | Bare-table probe `find_or_insert::<Block>(0x123456789abcdef0, ..)`, unwind 18, Kani 0.68.0: killed at 400 s by default; with `-Z unstable-options --cbmc-args --max-field-sensitivity-array-size 128`, 0 of 7255 failed in 19.4 s (2026-12-20, HEAD 6d0efe895).
   - Fact: Kani | Probe crate setup: a lib crate with path deps on `crates/nikaia-std` and `crates/unsafe/task-block`, its own `[workspace]`, `check-cfg = ['cfg(kani)']`, run with `cargo kani --harness NAME --exact`.
