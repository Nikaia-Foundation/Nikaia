1. **Biggest cost:** little. It was one red test, and most of the time went on the `cargo test --test it -- range_spelling::` and `pre-push` runs.
2. **Lookups:** only the body of `range_spelling.rs`, for what it counts as the old spelling and which markers exempt a line. The input's failing lines named the file and line.
3. **Checks:** I ran the changed program in both settings, `range_spelling::` (6 passed) and `pre-push` (green). I don't consider any of them wasted. I did no fails-before run on the old binary; the red log already showed the failure.
4. **One change:** `builder.md` should tell a builder who adds or edits a `.nika` file to run `it range_spelling::`, or better, `pre-push.nika` should run that scan on staged `.nika` files. That would have stopped this red before the batch.
5. **What the brief lacked:** `complete`.
6. Traps for the next builder:
   - `Fact: Core | Any `for ... in a..b` head in any `.nika` file of the tree fails `it range_spelling::`, even where the inclusive end is meant; write `a..<c`, or end the line with `// the end included` (2026-12-25, d4b04259b4).`
7. `Fact: none`
