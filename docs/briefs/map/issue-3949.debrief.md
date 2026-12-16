1. **Most cost:** finding a shape for a struct holding a text view that the checker and rustc both accept. I tried `text::Cursor` (missing ledger tether, `'static` lifetime), a direct field cut (NK2305), and a literal passed straight in (NK1105/NK1104). The bootstrap order was also costly: the runtime file had to stay out of the first `lower-std` with the old binary, or nikaia-std would not compile.
2. **Looked up:** where text methods get routed (`text_finds` in `check_core_method.nika` and `emit_core_calls.nika`); how runtime `.nika` files are re-exported (`lib.rs` `pub mod text`); that runtime tests run as `nikaia test --std`; that `measure.nika` copies only tracked files and reverses `switch.patch`; that the entry lives in `map.rs`, not `table.nika`.
3. **Checks:** lower-std/build cycles, runtime tests, the new tests under both settings, filtered `tests/compiler` runs, clippy, pre-push, and three `measure.nika` runs. Wasted: one `nikaia fmt` that rewrote whole files; a pre-push run on a split commit that the lowered digest made impossible; one test-block round refused by views-3 rules.
4. **Change:** builder.md should say that a defect fix and a step which both change lowered files cannot be split into two commits, because LOWERED_DIGEST covers all of them.
5. **What the issue lacked:**
   - `wrong I4`: *To build* item 3 names `table.nika`, but the slot-pointer entry is `OccupiedEntry` in `crates/nikaia-std/src/map.rs`.
   - `rules-gap`: the issue did not say the slot pointer alone raises the word-key workloads (k-nucleotide +8.5 M); no word-key figure existed for it.
   - `knowledge: Lowering | a new runtime .nika that needs an emitter fix must stay out of the first lower-std with the old binary, or nikaia-std fails to compile`
6. **Traps for the next builder:**
   - `Fact: Core | nikaia fmt on some crates/nikaia-compiler/src/*.nika at HEAD (emit_core_calls, check_core_method) rewrites hundreds of multi-line if conditions, so restore HEAD's text and re-apply your edit instead of committing the format.`
   - `Fact: Core | LOWERED_DIGEST in crates/nikaia-compiler/src/lowered.rs covers every lowered file, so lowered changes cannot be split across commits without turning lowered_digest_names_its_set red.`
   - `Fact: Checker and views | a struct field holding a text view must be cut through a local (let rest = self.rest) and must not receive a literal straight from a call, or NK2305/NK1105 follow.`
7. **For the next builder in this area:**
   - `Fact: Map benches | measure: nikaia run benches/map/measure.nika; it copies tracked files only and reverses benches/map/switch.patch, so regenerate the patch whenever map.rs changes.`
   - `Fact: Map benches | 2026-12-16, commit 55783bdb (std's lines, slot pointer), table vs hashbrown: naive 314.07/313.07 M, brc 297.53/294.80 M, 1brc 153.65/149.47 M, k-nucleotide 388.31/389.70 M, knuc 145.20/149.36 M.`
   - `Fact: Map benches | 2026-12-16, commit 8ae2c2bd vs ce8c3d42: std's own lines() took naive from 377.18 M to 316.90 M, table side.`
