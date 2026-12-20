1. **Most turns:** lower-std refusals in the moved code, one at a time. These were NK1103/NK1131 on `Vec[ref T]` projections, the D34 for-loop lending (NK2106), the missing `Vec.into_iter` and the `\{` escape (NK1184). On top of that, each compiler `.nika` change costs a cycle of about 10 minutes, because of the re-proving lower-std.
2. **Looked up:** how to turn a host trait `[H: Trait]` into a closure parameter, and how Rust callers pass `&mut |a: i64, e: &Expr| ...`. Also how `compiler::Name` reaches compiler items from crates/nikaia, where `crate.contracts` declares the Rust items, and that ParsedView carries `words`. The brief could have handed me all of these.
3. **Checks:**
   - Useful: `cargo check` for Rust slips, the cycle with its fixpoint md5, the touched `it` tests by module, and tests/compiler with `--filter keep/map/seed`. Clippy caught dead code.
   - Partly wasted: pre-push re-ran the two tests already red on develop each time (`let_moved_read_again` and `a_moving_field_taken_out_of_a_parameter_still_keeps_it`). Some cycles were spent on refusals that one probe on the old binary would have shown.
4. **One change:** a builder-facts line on host traits: "a host trait whose methods are pure lookups becomes `fn(...) -> T sync` parameters; Rust passes `&mut |..| ..`". That is the main pattern of this block.
5. **Issue lacked:**
   - The dependency order: trust.rs and panics.rs need parts of `foreign/` and the bounds orchestration moved first. `broke I7` (the slicing assumes contracts can go first).
   - Which items are already red on develop. `rules-gap`.
   - `knowledge: Slices | a lent element's field cannot be collected into Vec[ref T] through map today (NK1103/NK1131)`.
6. **Traps:**
   - `Fact: Core | commit.nika's flow fails with a pathspec error on deletions already staged; unstage them and add them with plain git add`
   - `Fact: Slices | a for over an owned let lends when an earlier binding made from the name is read after the loop (check_core_stmt_bound_as_walked), so clone the fields you insert or reorder`
   - `Fact: Syntax gaps | Vec has no into_iter, and interpolation is f"{a}"; a "\{" escape draws NK1184`
7. **Work area:**
   - `Fact: Self-hosting share | measure with target/fast/nikaia run tools/self-hosting.nika -- --share; 91.2 % on 2026-12-20 at 02522f92`
   - `Fact: Self-hosting share | B1 remaining Rust on 2026-12-20 at 02522f92: contracts/mod.rs 1124, trust.rs 414, panics.rs 304, check/mod.rs 943, host.rs 508, core.rs 170 lines`
   - `Fact: Self-hosting share | run 4 of #4183 (b2ffc550..02522f92, 2026-12-20) removed a net 1795 Rust lines from crates/nikaia/src, not counting lowered`
