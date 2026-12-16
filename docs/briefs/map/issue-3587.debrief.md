(The note says `a_map_built_in_the_block_grows_there.nika` changed on disk after my commit. I didn't change it after 896526e1 and couldn't check it without tools, so whoever touched it should check it against the commit.)

1. **Most cost:** the bootstrap. nikaia-std's lowered table must exist before the compiler builds, and the compiler must know `alloc_in` before it can lower the table. That took three rounds, about 40 minutes. Next came the `nikaia fmt` whole-file rewrites, which I re-applied onto HEAD's text by hand.
2. **Looked up:** how map calls are named and placed: `grown_place`, `check_core_place_in_block`, the `placed_in_block` readers, `places_of_task` and `callee_of`. Also how `measure.nika` builds a before side, and whether `MapTable`'s fields are `pub(crate)`.
3. **Checks run:** old-binary probes, three bootstrap cycles, the new tests, about 540 filtered tests, both settings, clippy, unit tests, pre-push and callgrind (run three times). Wasted: the first cycle, which hit the bootstrap failure, and my own `nikaia fmt` run.
4. **One change:** builder.md should say that a change to the signature of a `runtime/*.nika` function that `std`'s Rust calls needs a bootstrap. Build first with HEAD's `.nika`, `map.rs` and lowered file, then restore yours and lower.
5. **What the issue lacked:**
   - `broke I7`: "the operation asks the address" didn't say that `raw::alloc_in` has no old pointer, so the table can't ask. It can only be asked in the Rust glue.
   - `knowledge: Lowering | placed_in_block also drives the Text::new_in constructor branch, so a new placed kind needs its own fact and an exclusion there.`
   - `rules-gap`: no threshold for the measured figures.
6. Traps for the next builder:
   - `Fact: Core | nikaia fmt reformats all of check_core_stmt.nika and emit_core_calls.nika on HEAD (if-condition continuation indents); format a HEAD copy and apply only your diff.`
   - `Fact: Lowering | a call f[T](x) was opaque to callee_of until 896526e1; type arguments that are bare module paths (raw::Block) needed Path arms in check_core_type_argument and emit_call_filled.`
   - `Fact: Lowering | changing runtime/table.nika signatures that map.rs calls needs a bootstrap build with HEAD's map.rs, table.nika and lowered/table.rs.`
7. For the map area:
   - `Fact: Map table | runtime/table.nika takes [P: raw::Place] on allocating ops; map.rs Grows/Asked chooses the place, and Asked asks Where::of_address only on growth.`
   - `Fact: Map table | measure HEAD against the tree with a copy of benches/map/measure.nika: git archive HEAD for the before side, built with $NIKAIA_OLD.`
   - `Fact: Map table | 2026-12-15, 896526e1, callgrind, 1 unit, against HEAD a4c10918: 1brc 154,498,081→154,575,431 (+0.1 %), k-nucleotide 403,851,773→405,550,730 (+0.4 %), binary-trees 931,658,117→931,658,134.`
   - `Fact: Map table | the asked vacant insert inlined whole cost k-nucleotide +2.4 %, and with one extra call level +1.5 %; keep the room test inline and only the place dispatch out of line.`
