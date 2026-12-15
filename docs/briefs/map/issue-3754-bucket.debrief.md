1. **Most time:**
   - Two bootstrap cycles. The old binary's `lower-std` overwrote my hand-added `raw::Address` import, and the build failed once.
   - One full measuring round that measured nothing, because `git apply` silently skipped every path below the ignored `target/`.
   - Bisecting naive (E1, E2) on scratch sysroots.
2. **Looked up:**
   - How earlier runs measured: the script, the inputs and the patch were only in `/tmp/claude/...`, not the repository.
   - That `NIKAIA_SYSROOT` must name `crates/`.
   - Where the 1M-row and k-nucleotide inputs live.
   - That `raw::PointerMut` is `NonNull` and `to_address` is a trait method.
   - How `check --bounds` prints the table's figures.
3. **Checks:** map test filters (237 passed), the fails-before run, `--bounds`/`--asserts`, pre-push, clippy and three measuring rounds. Wasted:
   - the first measure run (sysroot path wrong);
   - the second (patch not applied);
   - the `@inline` hint try on `find` (identical count);
   - the clippy rerun after dropping `mut` (the warning was red on HEAD too).
4. **Brief:** name the measuring method and inputs the earlier runs used (the run directory, `NIKAIA_SYSROOT=X/crates`, `target/brc-bench/measurements-1000000.txt`, `target/game-bench/out/k-nucleotide.input`).
5. **The issue:**
   - `wrong I7`: it named "the entry working the bucket address out again" as naive's cost; handing the bucket back made naive worse (+12.4 % against +6.5 %).
   - `knowledge: Lowering | a std .nika calling a trait method the prelude brings (to_address) needs that trait in sysroot_package's index imports`.
   - `knowledge: Core | clippy -D warnings is red on develop at runtime/lowered/table.rs unused_mut (2026-12-15, 07d4a6e7)`.
6. **Traps:**
   - `Fact: Core | git apply run in a directory below the repository's ignored target/ applies nothing and exits 0; use patch -p1 -d DIR.`
   - `Fact: Lowering | adding an import to a lowered index needs it hand-added to runtime/lowered.rs after the old binary's first lower-std, then build, then lower-std again.`
   - `Fact: Measuring | NIKAIA_SYSROOT names the copy's crates/ directory, not its root.`
7. **Next builder in this area:**
   - `Fact: Map table | nikaia run benches/map/measure.nika [-- NAME...] counts the seven workloads with and without benches/map/switch.patch (needs the brc and game inputs first).`
   - `Fact: Map table | 2026-12-15, 53be7bce: switch against hashbrown: knuc +0.3 %, churn +4.4 %, brc +4.3 %, 1brc +2.6 %, naive +12.4 %, k-nucleotide +2.0 %, binary-trees 0.`
   - `Fact: Map table | 2026-12-15, 53be7bce: naive with only the entry on the index counts 394,974,140 (bucket 416,038,019, hashbrown 370,130,488); the bucket pointer in OccupiedEntry is the cost.`
   - `Fact: Map table | 2026-12-15, 53be7bce: table.nika --bounds 23/24 indexes, 190/207 operations; --asserts 228/228.`
