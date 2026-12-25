1. **Most cost:** tracing where `get` flattens a `T??`. The `std_receivers` fact pointed nowhere (`where.nika` found 0 calls), and I grepped `map_gets`, `std_gets` and `substitute` before finding `check_core_expr_flat_get`. The second cost was a second build cycle: the checker fix alone lowered without `.copied()`, so it failed with NK1343.
2. **Look-ups the brief could have handed me:** the flattening for `get` (`check_core_expr_flat_get`, `flat_reads`, `index::flat`), ADR-collections-v4 D23, and that `method_callees` is keyed by the receiver's id.
3. **Checks:** two lower-std/build cycles, the shape matrix on the old and new binaries, `nikaia test --known`, the new test in both settings, `--filter nullable`, clippy and pre-push. Pre-push's expectations step (977 tests) was needed, since an NK1103 went away. None were wasted. One probe was wasted: a `return words.first()` helper ran into NK1131, which is by design.
4. **Biggest saving:** a builder.md line saying that a fix which changes a read's type also has to decide its copy-out (`copied_reads` or `copied_walks`). That should be probed on a number, a text literal and an owned text before the first build.
5. **What the issue lacked:**
   - `wrong I7`: the suspected `check_core_ops_coalesce` was not the cause. The cause was `check_core_expr_flat_get` (`check_core_expr.nika`), which flattened only `get`.
   - `broke I7`: the issue did not name the twin that already works, `v.get(0)` on the same list. That shape gives the answer in one probe.
   - `knowledge: Lowering and lower-std | a flattened read is emitted as nikaia_std::index::flat(..), plus .copied() only where the checker records copied_reads`.
6. Traps the next builder will meet:
   - `Fact: Core | the std_receivers / tools/check_core_method.nika row of "Where things live" is stale: where.nika finds no std_receivers; std method signatures live in crates/nikaia-std/std.contracts as [fn."Vec::first"]`.
   - `Fact: Probes | a Vec[String?] literal that mixes text and null is owned Text, not &'static str, so a probe of a view must leave the null out`.
   - `Fact: Lowering and lower-std | a typed let that keeps v.first() of owned text is NK1343 on develop (a Found of #4539), where get gives NK1102; use ?.clone() in probes`.
7. `Fact: none`
