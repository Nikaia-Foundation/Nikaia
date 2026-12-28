1. **Cost:** little overall, about 8 tool calls and no build. Most of it went on tracing which commit had already done *To build* 1: three `git log -S`/`-G` searches, because the `-S` hits stopped at the crate move 91380593c7.
2. **Looked up:** the fixing commit 3e7c24c42c (`Fixes #2715`, 2026-11-30), the `par_fold` and `words:` syntax (from existing tests), and the `same_line` rule (Part II 10.8, ADR-grammar-syntax-v1 D17). The brief could have named the commit and `par_fold_limit_option.nika` / `grammar_same_line.nika` as templates.
3. **Checks:** the probe, a `words:` probe, the new test twice with `--both-settings` (the second after adding the `words:` case), pre-push and the commit dry run. None was wasted. Fails-before was not run: I had no unfixed compiler at hand and did not build one from before 3e7c24c42c.
4. **One change:** when an issue's state note says the code already changed, have the driver run the probe and name the fixing commit, so the brief reads "only the test is missing".
5. **Issue lacked** (I did not open `docs/issues.md` in this run, so I give no rule numbers I can't vouch for):
   - `rules-gap` (unchecked against I1-I13): *To build* 1 was still listed as work although #2715 had finished it; the state note saw the new code but named no commit.
   - `rules-gap` (unchecked, may be a `broke`): no runnable probe; the note says "Not run", and one run would have shown that it passes.
   - My report's `Issue: complete` was therefore too generous; these two points belong there.
6. **Traps:**
   - `Fact: Probes | For an old issue, search the fix by the new code's text with a glob over all homes of the file (git log -S'TEXT' -- '*emit_core_leaves*.nika'), since the compiler's Nikaia moved crates on 2026-12-14 (91380593c7) and a search on today's path stops there.`
7. **Same area (grammar entries):**
   - `Fact: Grammar entries | emit_grammar_context(words) in emit_grammar.nika writes the LineBreaks parse context for @stream walks, readers and par_fold entries (3e7c24c42c, 2026-11-30); the par_fold words: branch in emit_core_leaves.nika writes the same context inline.`
   - `Fact: Grammar entries | par_fold_same_line.nika covers par_fold with same_line over text and Bytes, at piece: 4 and the default, and words: over text only; words: over Bytes passed in a probe but is not pinned (2dbba093, 2026-12-22).`
