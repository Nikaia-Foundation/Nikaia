1. **Most cost:** tracing where a struct gets `<'a>`. Three sets each decide it separately (`views.nika` `borrowing_types`, `emit_tables.nika` `emit_tables_borrowing_structs_beside`, `declared.nika` `tethered_fields`), plus the spelling in `emit_core_types.nika`. Next came the `fmt` detour, then the background cycles (about 15 minutes).
2. **Looked up:** ADR-text-positions-v3 D6 (is a Cursor field meant?), the std Rust definitions `Cursor<'s>` and `Match<'s>`, `emit_fn_a_match_by_value` (the #3166 precedent), how `EmitLifetimes` is tested (`==` is not used; a match helper is), and the `known/` test layout.
3. **Checks:** the probe on `$NIKAIA_OLD`, neighbour probes (enum, `Vec`, option, nested), the cycle plus a fixpoint, `--known`, five filter groups, clippy, pre-push. Wasted: `nikaia fmt` with the stale binary, plus a HEAD `fmt` on a scratch copy that showed HEAD's files are not fmt-clean either.
4. **Change:** builder-facts says "`nikaia fmt` every compiler `.nika` you change". It should say HEAD's files are not all fmt-clean (2026-12-15) and pre-push checks only `cargo fmt`, so a builder edits by hand and leaves `fmt` out.
5. **Issue judged:**
   - `wrong I7`: the suspected cause, a missing view mark on the contract, was false. No pass reads such a mark; the struct-lifetime sets count only `ref` types and the program's own types.
   - `rules-gap`: the issue named only `text::Cursor`, though `text::Match` fails the same way. No rule asks a Found to try the sibling std types.
   - `knowledge: Lowering and lower-std | a struct's lifetime comes from three sets (views.nika borrowing_types, emit_tables.nika emit_tables_borrowing_structs_beside, declared.nika tethered_fields) plus emit_core_types' spelling, and a fix must touch all four.`
6. **Traps:**
   - `Fact: Core | HEAD's crates/nikaia-compiler/src/*.nika are not all in nikaia fmt's current style (emit_core_types.nika reflows at line 275, 2026-12-15, 857cdc29d), and pre-push checks only cargo fmt, so edit by hand rather than running nikaia fmt.`
   - `Fact: Lowering and lower-std | a field of std's text::Cursor or text::Match in a struct that is held in a keeper (tether) has no Rebase impl in std; this shape is unprobed (2026-12-15, db5cc6cf).`
7. `Fact: none`
