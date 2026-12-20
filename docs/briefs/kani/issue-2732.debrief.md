1. **What cost the most:** finding out that CBMC cannot fold heap reads. I wrote many k17 harnesses: System, Outside and Block places, then write_bytes, byte loops and typed stores. Several runs went to 240 s timeouts, and one unwind-2/5 "pass" had 9697 undetermined checks. Only then did the standalone `tid` crate isolate the 64-byte limit (h_64 folds, h_65 does not).
2. **What I looked up that the brief could have given me:**
   - the harness shape and unwind 9 (emit_function.nika:3520);
   - that the program's `#[global_allocator]` is task-block;
   - that `TypeId ==` goes through the `type_id_eq` intrinsic, which transmutes to u128.
3. **Checks:**
   - Useful: cargo kani on the k17 and tid harnesses; cargo kani and cargo test for text-key and task-block; clippy; fmt; the fast build; pre-push.
   - Wasted: the `vec!` harnesses (allocator-api2 loops), `h_block_mem` (its allocation path was cut), the low-unwind "passes", and the bare `g_table` run killed at 240 s.
4. **One change:** builder.md or the brief should say to read the CBMC log's "undetermined" count and unwinding lines before trusting a SUCCESSFUL. Better still, give a small standalone Kani crate template for testing folding.
5. **What the issue lacked:**
   - `wrong I7`: the issue implied the group probe alone needed a bound. The real limits are CBMC's 64-byte field-sensitivity on arena memory and `TypeId` equality.
   - `rules-gap`: there was no time limit per harness, and nothing said which allocator the harness runs under.
   - `knowledge: Kani` | `nikaia test --kani` uses task-block as the global allocator, so every heap object sits in a 64 KiB segment.
6. Traps:
   - Fact: Kani | CBMC folds no read of a heap object over 64 bytes (`--max-field-sensitivity-array-size`, default 64), so loops over table control bytes in task-block segments unroll to the unwind bound.
   - Fact: Kani | `TypeId ==` goes through the `type_id_eq` intrinsic, a u128 transmute CBMC cannot fold; text-key's `same` now compares the two pointers under cfg(kani) (59fb2ee4).
   - Fact: Kani | `vec!` in a harness brings in allocator-api2 loops that are unbounded at low unwind, so use stack arrays.
7. For the next builder in this area:
   - Fact: Kani | the tools are Kani 0.68.0 / CBMC 6.11.0, and the key files are lowered/table.rs:267 (the probe loop), task-block lib.rs 892-899 (the chain walks) and emit_function.nika:3520 (the harness).
   - Fact: Kani | measured 2026-12-20 at 59fb2ee4: with the size limit raised to 65536 the heap read folds, but a trivial harness then takes 331 s; at the default 64, a 64-byte read folds and a 65-byte read does not.
   - Fact: Kani | measured 2026-12-20 at 59fb2ee4: `same_long_key::<i64>` went from 13 s and 32 unwinding steps to 0 steps; the `map_table_with_capacity` plus `find_or_insert` harness still runs past 240 s.
