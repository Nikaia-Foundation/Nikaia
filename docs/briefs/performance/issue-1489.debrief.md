1. **Most cost:** working out whether the emitter may write `unsafe` at all. That meant reading `task-block/src/lib.rs` (where segments come from, `Place`), the `unsafe_code` notes in `nikaia-std/lib.rs`, ADR-218 D4/D5 and ADR-378 D2/D3. It took about 15 turns, and I reached the conflict only after I had started planning the build.
2. **Looked up that the brief could have handed me:** ADR-218 D4 and ADR-378, which limit the emitter's `unsafe`. The two places that emit `vec![v; n]` (`emit_core_places.nika` `emit_core_list_repeat`, and the resize merge in `emit_stmt.nika`). How `segment()` and `whole` get their memory. That the benchmark's table is `[]` + `resize`, not `vec[v; n]`.
3. **Checks:** one lowering probe (`nikaia lower p.nika`), which settled both emit sites and is worth keeping, and the disk check. None were wasted, and I did no build. The binary was older than HEAD, which did not matter for a lowering probe.
4. **One change:** the brief's rule list should add: "An issue that has the emitter write `unsafe`, or adds an `unsafe` API, is checked against ADR-218 D4 and ADR-378 D2/D3 before planning." That one line would have ended the run in about 5 turns.
5. **What the issue lacked:**
   - `broke I6`: no ADR covers the `unsafe` call the emitter is ordered to write, and the issue doesn't say "no decision yet".
   - `wrong I4a`: step 3 says a block's untouched memory is zero pages from the operating system, but segments come from malloc or reused spares. My report tagged this `broke I4a`; `wrong` is the correct tag.
   - `broke I11`: the issue names no files: not `task-block/README.md` (the list of every `unsafe`), and not the emitter's resize merge.
   - `knowledge: Lowering | Rust's std System.alloc_zeroed at page alignment does an aligned alloc plus memset, so only mmap gives untouched zero pages.`
6. **Traps for the next builder:**
   - Fact: Lowering | Generated code may hold `unsafe` only around foreign calls and `nikaia_std::proven` operations (ADR-218 D4, ADR-378 D2/D3), so a new `unsafe` API for the emitter needs a decision first.
   - Fact: Lowering | `[]` followed by `resize(n, v)` is merged by `emit_stmt.nika` into `vec![v; n]` or `List::from_elem_in`, a second emit site beside `emit_core_list_repeat`.
