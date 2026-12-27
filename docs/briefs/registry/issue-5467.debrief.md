1. **Cost:** The largest cost was finding every place a dropped view can leave (tail, arm, name, nullable, field, list, tuple), with a matrix of about 30 programs. After that came waiting: pre-push took over 10 minutes with 69 files staged, because its warnings census lowers everything while the driver's own checks ran.
2. **Looked up:** how `text_tiers.nika` decides owned, view or both (`flow_value`, `tier_block`, `tier_struct_field`), where the checker reads it (`expect_kept`, `check_function_action`), and which Rust files copy a new `Parsed` field.
3. **Checks:** Useful were the matrix, `lower-std` twice, the `view`, `own_text`, `tier` and `a_choice_` filters, `it -- text_tiers views`, clippy and pre-push. Wasted were a clippy run cut off by my own `head`, a `units::` filter that matched 0 tests, one `--bless` without a `.stderr` file, and a wait loop that ran into its time limit.
4. **One change:** builder.md should say that pre-push runs the whole warnings census when compiler files are staged, so start it in the background with a long timeout. `warnings.nika` on compiler files is then not needed separately.
5. **The issue lacked:**
   - `rules-gap`: the existing test `a_choice_viewing_a_temporary_is_refused` recorded the wrong refusal as expected, and the issue did not name it.
   - `knowledge: Lowering | A new view field on `ParsedView` adds a lifetime, so `check/mod.rs` and `contracts/mod.rs` in `crates/nikaia/src` each need one more lifetime argument.`
6. **Traps:**
   - `Fact: Core | `nikaia test --bless` writes no `.stderr` for a refused program unless an empty `.stderr` file already exists.`
   - `Fact: Core | `nikaia test` rewrites the `toolchain` line of `tests/compiler/nikaia.lock` where the local rustc is newer; put it back before committing.`
   - `Fact: Core | `crates/nikaia-compiler/src/text_tiers.nika` is not fmt-clean at 133c2d01 (2026-12-26): `nikaia fmt` rewrites about 270 unrelated lines.`
7. **Work area:**
   - `Fact: Text tiers | `text_tiers.nika` decides the kinds and marks `dropped_views`; `expect_kept` in `check_expect.nika` and `check_function_action` in `check_function.nika` refuse the marked values.`
   - `Fact: Text tiers | Measure with `nikaia test --both-settings --project tests/compiler --filter view`: 500 passed on 2026-12-26, on the tree committed as 133c2d01.`
   - `Fact: Text tiers | Still NK1343 at 133c2d01 (2026-12-26): a view of a temporary handed back by a lambda, in a field of a `let` struct whose field takes both kinds, and pushed beside a real view into a returned list.`
