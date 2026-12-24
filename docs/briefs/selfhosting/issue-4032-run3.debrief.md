1. **Most cost:** waiting on check cycles (tests, clippy, pre-push), run four times. The repeats came from two garbled `..=` messages left by run 2, then from slips in my own new test: a lost newline, `grammar` used as a variable name, Rust's `\` line continuations, and needless `.clone()`s.
2. **Looked up:** who reads a span's end (`type_rules.rs` `across_files`, `sysroot_cache.nika` `sysroot_declared_text`), and that the `async`/`limit:` refusals are worded in `parse_findings.nika`.
3. **Checks:** `lower-std` fixpoint, fmt, clippy, the 11 filtered programs, pre-push, and the new `span` case on `$NIKAIA_OLD` (NK1343). Wasted: the first clippy run (output cut by `head`, exit code lost), and two red pre-push runs over warnings in the new test, plus one run whose test did not parse.
4. **One change:** builder.md should say to run `nikaia fmt`, the single test and `scripts/warnings.nika -- FILE` on a new test before any full cycle.
5. **What the issue lacked:**
   - `broke I11`: "must not change `parser/mod.rs`" conflicts with item 4, which needs the Rust parser's tree.
   - `broke I8`: "ASTs are equal" does not say whether span ends count, nor that refusal wording must match.
   - `knowledge: Core | nikaia test rewrites tests/compiler/nikaia.lock and packages/parser-generator/nikaia.lock; restore them before committing.`
6. Traps:
   - `Fact: Core | grammar is a reserved word, so let grammar = … does not parse.`
   - `Fact: Core | After a scripted text replacement over a grammar, compare its string literals with the original; a tree comparison does not see wording.`
   - `Fact: Tests and the gate | Take clippy's exit code from a log file; piped through head, its warnings about unused rules and dependencies hide the result.`
7. For the same area:
   - `Fact: Grammar move | Key files: parser_grammar.nika, parser_compare.nika, tree_before_the_passes in parser/mod.rs; measure with target/fast/nikaia grammars FILE….`
   - `Fact: Grammar move | nikaia grammars: tests/compiler/tests 3996 the same, 27 refused by both, 0 differ; crates/nikaia-compiler/src 290 the same, 0 differ (2026-12-23, work tree just before 8f4f5107; only two message texts changed in the grammar after).`
   - `Fact: Grammar move | The comparison ignores whitespace and comments at span ends, how many spans is not counted; #557 must cut them before the switch, since sysroot_declared_text and across_files slice source by a span's end (2026-12-23, 8f4f5107).`
