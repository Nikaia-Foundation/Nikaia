**(1) Most cost:** three build cycles, at 10 to 18 minutes each because `lower-std` re-proves the ledger. The first build typed the list's `let` but not the element, and I only found that after building. Lowering one typed probe (`let p: Vec[f64] = []; for x in p.iter() {...}`) first would have shown that a typed walk also needs `let x = *x;` (`copied_loop_bindings`). Another cycle went on the `.iter()` form, which isn't a place, so the walk's lending flag stayed false.

**(2) Looked up:** where the emitter writes a let's type when none is written (`facts.number_lets`, `emit_stmt_annotation`), and how a lending walk's element gets dereferenced (`copied_loop_bindings` in `emit_stmt_loop_copies`, set in `check_core_stmt_for` by `lent || lent_by_a_call`). The brief could have named both.

**(3) Checks:** issue probe before and after; the new test on the unfixed binary (NK1343 at all four shapes) and with `--both-settings`; #3296's two tests; pre-push; `--only expectations` (889); clippy; the `lower-std` fixpoint. Wasted: the post-build probe runs of cycle 1, which `nikaia lower` plus a grep of the `.rs` would have replaced. Also the `nikaia fmt` pass on the whole files: it changed about 150 lines that weren't mine, and I had to rebuild those files by hand from HEAD plus my hunks.

**(4) One change:** builder.md: "Before building a checker fix that changes emitted Rust, lower the *typed* twin of the probe and diff its `.rs` against the failing one; every difference is a fact the fix must set."

**(5) Issue lacked:**
- `knowledge: Lowering | a typed list walked by a lending for emits "let x = *x;" from copied_loop_bindings, so typing only the list's let is not enough`
- `rules-gap`: the issue named only the typed-`let` shape. A parameter, a return and the `.iter()` form fail for the same cause, and no rule asks an issue to list its sibling shapes.

**(6)**
- Fact: Core | `nikaia fmt` on `check_arguments.nika` and `check_core_leaves.nika` re-indents the bodies after multi-line `if` conditions on develop itself, so format only your own hunks, or rebuild the file from `git show HEAD:` plus your hunks.
- Fact: Lowering | `number_lets[let span.start]` is how the checker writes a Rust type on an untyped `let` (`Vec<i64>`).

**(7)**
- Fact: none (no topic section was named)
