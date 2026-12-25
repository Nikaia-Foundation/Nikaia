1. **Most time:** running the tests with recorded reports one process each: 16 minutes for about 340 names, because `nikaia test --filter` takes one text. Next was finding that an `expectations` run does not cover `.asserts`, `.bounds` or `.sharing` files, so 19 moved recordings showed up only in later runs.
2. **Looked up:** where statement ends are read in the checker (`type_rules.nika`, `check_core_stmt.nika`, `check_walks.nika`), that `Trivia::cut` already existed, how `render.nika` draws a caret, and how to print a node's span (no tool does; I wrote a throwaway example).
3. **Checks:** build, `lower-std` fixpoint, pre-push (1105 expectations), 401 `it` tests, clippy, the report tests, both new tests with `--both-settings`. Wasted: one `it` run whose summary my grep cut off, and the `dump` example, which prints Rust and no spans. The first `expectations` run, on the statement-only fix, was useful: it showed the type rule leaning on the overrun.
4. **One change:** in `builder.md`, say that a change to spans or lines also runs the tests with `.asserts`, `.bounds` and `.sharing` files, and give one command for them (a `--filter` that takes several names, or a filter by recording kind).
5. **Issue lacked:**
   - `rules-gap`: a visible symptom. The issue showed only bytes in a tree no command prints yet; the caret under `break // comment` shows it in one `nikaia check`.
   - `rules-gap`: that declarations and attributes take their span the same way.
   - `knowledge: Lowering and lower-std | Trivia::cut in crates/nikaia/src/parser/mod.rs ends a span at the node's last token, while a bare _span runs on to the next token.`
6. **Traps:**
   - Fact: Core | The `expectations` step runs only tests with a `.stderr` or `.stops`, so a change that moves a line or span must also run the tests with `.asserts`, `.bounds` or `.sharing` recordings.
   - Fact: Lowering and lower-std | An assert the compiler writes takes its line from the span given in `type_rules.nika`, so changing where a node ends moves rows of `--asserts`.
7. **Next builder in this area:**
   - Fact: Syntax tree and spans | Key files are `crates/nikaia/src/parser/mod.rs` (`Trivia::cut`), `parser_leaves.nika` (`PrTrivia::cut`), `check_tree.nika` (the JSON walk) and `render.nika` (`spanned_width`, the caret).
   - Fact: Syntax tree and spans | No command prints spans; a throwaway example under `crates/nikaia/examples/` that calls `parse_to_ast` does, and on 2026-12-24 (b58839c6) it gave the `let` of #5052's probe 13..26.
