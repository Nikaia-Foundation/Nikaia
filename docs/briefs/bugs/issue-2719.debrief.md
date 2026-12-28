1. **Most time:** waiting on wall-clock time. That was three `lower-std` and build cycles and one `it` run of 11 minutes. Two of the cycles were wasted on slips the old binary's `lower-std` would have caught in seconds. First, the helper name `named` was already taken in `paths.nika` (NK1148). Second, putting a text parameter into an owned struct field drew NK1106.
2. **Looked up:** how labels are drawn (`CheckLabel`, `render.nika`, `word_in`, which matches whole words only), and that `FnArg` and `FieldDef` carry their own `span` while `ConfigParam` has none. Also where NK1261 is built: `types_text_by_ref` in `types.nika`. The issue named `check_walked.nika` but not this site.
3. **Checks:** probes on the old and new binary, `lower-std` fixpoint, the 16 recorded programs plus the new ones, a fails-before run on `$NIKAIA_OLD`, 7 `it` modules, `cargo fmt`, pre-push. The six `it` modules I picked because they mention labels were probably wasted: they read messages, not rendered output. Only `text_views::` was needed.
4. **Biggest saver:** have builder.md tell builders to run a plain `target/fast/nikaia lower-std` after each `.nika` edit, before starting the background cycle. It refuses in seconds, and that would have saved two cycles.
5. **What the issue lacked:**
   - `wrong I7: the label that "underlines the word where it first appears" does not exist; NK1261 had labels: [] and spanned the whole item.`
   - `broke I11: the NK1261 site (types.nika, types_text_by_ref and its callers in item_types) was not named; only check_walked.nika was.`
   - `rules-gap: the issue did not list the sibling shapes merged the same way (NK1257 on two ref i64 parameters, two ref String fields, trait method parameters), each probed and fixed here.`
6. Traps:
   - `Fact: Core | A new top-level fn in crates/nikaia-std/src/compiler/*.nika shares one namespace with every other file there, so a short name (named) draws NK1148; grep the directory for the name first.`
   - `Fact: Lowering | A String parameter is a view, so storing it in a struct field (CheckLabel.word) needs .clone() or the lowering refuses with NK1106.`
   - `Fact: Tests and the gate | Moving a finding's caret re-records lsp_diagnostics.stdout (the LSP range) along with the .stderr files; grep tests/compiler for the code first.`
7. `Fact: none`
