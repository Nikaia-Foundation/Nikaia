1. **Most time:** the lowering defect (NK1343 on an option made in the call) cost one failed cycle and one extra bootstrap cycle. Two pre-push runs of 5 to 10 minutes each came next.
2. **Looked up:** which flags the parser sets without a word in the source (`parser/mod.rs`), what `text_tiers::refine` changes, `emit_core_args.nika`'s binding of arguments, and the previous run's report. The brief's `Facts:` sections were not in the prompt.
3. **Checks:** 7 `check_tree` blocks, the new program on the old and new compiler, five neighbour filters, clippy, pre-push twice, and a walk over 5,317 parsed files. Wasted: seven std filters with spaces (0 tests ran), one clippy run whose result my `head` cut off, and one build before I had probed the new call shape.
4. **One change:** builder.md should say to probe a changed helper's new call shape (here an owned `String?` argument beside a `mut` one) before the first cycle.
5. **Issue:**
   - `wrong I7`: a receiver's `is_ref` is listed as written, but the parser sets it for a bare `self` too.
   - `rules-gap`: D2 gives no form for lists of marks, or of names with some missing (`mut_names`, `param_keeps`, `param_names`).
   - `rules-gap`: the issue names `inclusive` of a range, which `name` already says.
   - `knowledge: Syntax tree output | parse_to_ast runs the text tiers, which set is_view on types nobody wrote ref on.`
6. **Traps:**
   - `Fact: Core | nikaia test --std --filter matches the block's name with underscores (a_file_s_tree_is_one), and a filter with spaces ran 0 tests and printed ok.`
   - `Fact: Lowering and lower-std | An argument made in the call that reads what a mut argument changes is bound in a let before the call (emit_call_hoisted, emit_core_args), so a borrow of a temporary there is an emitter defect.`
7. **Same area:**
   - `Fact: Syntax tree output | The walk is crates/nikaia-compiler/src/check_tree.nika; test it with nikaia test --std --filter tree (8 tests, 7 of them its own, 2026-12-25, 7152726a8b).`
   - `Fact: Syntax tree output | Give check_tree_file the tree of parse_unrefined and complete_package, with parsed.expr_spans, not that of parse_to_ast.`
   - `Fact: Syntax tree output | 5,317 of 5,375 tracked .nika files parsed alone, 2,150,260 nodes, all strict JSON (2026-12-25, tree of 7152726a8b).`
   - `Fact: Syntax tree output | A real parse is checked with a throwaway crates/nikaia/examples/*.rs that calls check_tree_file, deleted before the commit.`
