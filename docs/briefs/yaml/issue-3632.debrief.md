1. **Most cost:** three build cycles of about 10 minutes each. The second was needed because the keep put wrote `put_viewed(given_whole(s))`. `block::Text` is `Viewed`, but the later reput writes `put_viewed(format!(..))` (`&String`). A `views.rs` try that turned out useless cost one more build.
2. **Looked up:** how the tier pass hands per-node decisions to the buffer pass (`given_pushes` → `BufferAsk.given`, through `parser/mod.rs` and `keep.rs`). Also where NK2302 is raised (`views.nika` `rsrc_report`/`rsrc_block`), and that `views.rs` `own_buffer` sees `parsed`. None of this was in the brief.
3. **Checks:** probes on 10 shapes, `lower-std` fixpoint, clippy, pre-push with expectations, `it views text_tiers::`, and program filters in both settings.
   - Wasted: the `views.rs` own_buffer change (reverted) and one rerun of the flaky test.
   - `--known` moved other issues' tests, which I had to put back by hand.
4. **One change:** make `nikaia test --known` take `--filter` (or `--issue N`), or say in builder.md that it moves every passing known test.
5. **Issue:**
   - `knowledge: Lowering and lower-std | a buffer put into the keep must be the same Rust type as its later puts (a reput writes put_viewed(format!(..)), &String), so a copied view is put as String, not block::Text.`
   - Otherwise complete: the issue had a probe, the expected output and a traced cause, and the cause was right.
6. **Traps:**
   - Fact: Core | `nikaia test --known` moves every known test that passes, other issues' too; put theirs back with `git checkout -- tests/compiler/tests/known/NAME.*` and delete the copies it made in `tests/`.
   - Fact: Checker and views | `views.nika` `rsrc_block` binds an assigned local's reach as a union, so a new compound or derived assignment form must decide there whether it adds a view.
   - Fact: Lowering and lower-std | a decision of the text tiers reaches the buffer plan only through a field of `TextTiers` → `Parsed` (parser/mod.rs, 3 places) → `BufferAsk` (contracts/keep.rs); the views pass sees `parsed` only through `own_buffer` in views.rs.
7. **Same work area next time:**
   - Fact: Checker and views | grown `let mut` views (#3135, #3632): `text_tiers.nika` `tier_statement` (grown_lets), `buffers.nika` `made_here`, `emit_stmt.nika` kept-put path; probe with `nikaia run` on a 15-line program, 2026-12-12, commit 460fde84.
