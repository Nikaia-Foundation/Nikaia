1. **Most turns:** step 1's layout. I tried a second nullable field, then one nullable struct (NK2105), then a pointer of `u8` alone (unused type parameters, NK1343). Each failure was learned only after a build. Step 4 took next: two iterator variants were built and measured before `drain(fn)`, and the generic `impl Iterator` fix cost one build cycle.
2. **Looked up:** the bench's build and measure setup (manifest, `runtime.toml`, `std_map` with the workload written into the source), and that `raw::static_bytes` (D17) is not built yet. Also D5 (no mask bits), D14 (the index lowers to `.add`), the spelling `fn(mut V)` / `fn(keep T)`, and `simd::Fixed::from` with `::`.
3. **Checks:** callgrind per variant (all needed), cachegrind twice (one wasted on a wrong grep pattern), the iterator and collect tests, the fixpoint, and pre-push with expectations. Partly wasted: the struct-copy probes (four, when one with a method call on `self` would have settled it) and the re-lower after taking the fmt hunks out.
4. **One change:** the brief should carry a ready measure script for `benches/map`: the manifest, `runtime.toml`, std builds with the workload in the source, and callgrind and cachegrind with the counters to grep.
5. **What the issue lacked:**
   - `wrong I7`: the five figures do not match what each change saves (1.4/2.2/8.9/2.8/4.9 M against 6.0/4.0/4.6/1.5/9.9 M).
   - `broke I5`: item 1 does not say how an empty table holds a second pointer without D17.
   - `knowledge: Measuring | the README's figures predate later compiler gains; re-measure the start on HEAD (knuc was 171.4 M on 2026-12-13, not 195.8 M).`
6. **Traps for the next builder:**
   - `Fact: Probes | a struct is never copied implicitly, so `let r = self.field ?? return` of a struct type followed by a method call on `self` draws NK2105, even when every field is a raw pointer.`
   - `Fact: Probes | a cut `p[0..<n]` of a raw pointer is a view of `p`, so handing `p` itself to a call while the cut lives draws NK2305; hand on `p.cast[T]()` instead.`
   - `Fact: Probes | a generic struct with a type parameter no field uses passes `check` and fails in rustc (E0392, NK1343).`
   - `Fact: Measuring | a function value called from two sites in a hot loop may be inlined twice and cost more (brc +6.0 M); keep a cold path to one call site.`
7. **For the next builder in `benches/map`:**
   - `Fact: Map reference table | measure with nikaia build (opt-level 3, codegen-units 1, debug line-tables-only), runtime.toml io-method blocking and user-pool 1, then valgrind --tool=callgrind --branch-sim=yes BIN WORKLOAD.`
   - `Fact: Map reference table | 2026-12-13 at f96eda6c: knuc 156,187,742 Ir, churn 16,927,350, brc 245,948,716; std 149,987,698 / 16,160,331 / 294,715,564.`
   - `Fact: Map reference table | 2026-12-13 at 2a92c1da: a generic impl Iterator walk over the table costs knuc +9 to +10 M Ir against a Vec, because its next is not inlined; drain(fn) is cheaper.`
