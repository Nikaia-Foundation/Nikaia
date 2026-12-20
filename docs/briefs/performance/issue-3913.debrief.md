1. **Most time:** reading `map.rs`, `hash.nika` and `table.nika` to find where a text key is compared, then the three `measure.nika` runs. Each run took about a minute, so the reading cost more than the measuring.
2. **Looked up:** that short keys never call `memcmp` (`same_text` in `runtime/hash.nika` compares two words). Also that each `std` copy keeps its lowered Rust under `runtime/lowered/`, so a quick test of a change edits `lowered/hash.rs` in `target/map-measure/table`, not the `.nika` file.
3. **Checks run:** the baseline `measure.nika` for the three text-key workloads, two variants on the table side only (no compare; length only), `--bounds` and `--asserts` of `table.nika`, and `pre-push`. None was wasted. The first `--bounds` call printed the whole `std`; the second one, filtered to `table.nika`, was the one I needed.
4. **Brief or builder.md change:** "Before building a cost-saving change, measure what it can save at most: a variant with the costed operation removed, on a copy of the side being measured." That one bound settled this issue in three runs.
5. **What the issue lacked:**
   - `wrong I7`: it names "the stored key's pointer load and `memcmp` per compared slot" as what is left, but short keys never call `memcmp`. Even a compare of only the length counts more than hashbrown on brc and naive.
   - `broke I7`: the cause was left unmarked, without the check that would settle it (removing the compare).
   - `knowledge: Measuring | measure.nika's std copies are plain directories under target/map-measure/{hashbrown,table}, so one side's lowered file can be edited by hand and rebuilt alone to bound a change.`
6. **Trap for the next builder:**
   - `Fact: Measuring | measure.nika rebuilds target/map-measure/{side} from the working tree on every run, so a hand edit to a copy is measured only by building that side yourself (the build and callgrind commands of its count function).`
7. **For the next builder in this area:**
   - `Fact: Measuring | Text-key map gap bound, 2026-12-15 on d1bbddd4b (callgrind, measure.nika's method): with no stored-key compare the table counts brc 290,764,743, 1brc 145,331,761, naive 365,282,366 against hashbrown's 294,800,332 / 149,507,058 / 370,131,301.`
   - `Fact: Measuring | With a length-only compare, 2026-12-15 on d1bbddd4b: brc 296,670,916, 1brc 146,389,984, naive 370,943,516, so the remaining gap is the caller loop's compiled code (register pressure, branch layout), not the compare.`
   - `Fact: Measuring | nikaia run benches/map/measure.nika -- 1brc naive brc takes about 55 s wall time (2026-12-15).`
