Result: done
Tests: `nikaia test --both-settings --project tests/compiler --filter grammar_`: 213 passed, 0 failed (before the first commit); `--filter grammar_output` after the item 2 change: 6 passed, 0 failed; the old compiler refuses both new test programs with `NK1117`; generated Rust of 222 grammar test programs without an `output` line is byte-identical between old and new compiler; full suite and the `cargo` specification test not run
Gate: green (pre-push on both commits, with some steps skipped by the script itself; clippy green before the first commit)
Deviation: the `Bytes` entry of the issue's test moved into a grammar of its own, because one grammar with `span` may not take both text and `Bytes` (`NK1187`); `packages/parser-generator/src/parser.nika` and `codegen_expr.nika` changed though item 1 does not list them, to tell whether a grammar has an `output` line and to bind the names in a step and for a guard in a repeated sequence; where an inner name equals the label the inner one wins, as in the checker; one extra test, `grammar_output_hands_names_on_in_a_sequence`
Found: `(s:text(d:N) if(d < 5) ";")+` is accepted by the checker and then fails: `error[NK1343]: Internal compiler error.` with ``cannot find value `d` `` (seen on the old compiler, 9bcd26473c)
Found: `s:text(s:N ",")` in a rule with an `i64` result fails with `error[NK1343]: Internal compiler error.`, mismatched types (seen on the old compiler, 9bcd26473c)
Found: `s:span(d:N) if(d < 5)` is refused with ``error[NK1117]: `d` isn't declared anywhere``, so the guard does not see a name inside a labelled span (seen on the old compiler, 9bcd26473c)
Found: `s:(text(d:N)) if(d < 5)` is refused with ``error[NK1117]: `d` isn't declared anywhere``, so the guard does not see the name once the `text(..)` is in parentheses (seen on the old compiler, 9bcd26473c)
Needs: none
Changelog: In a grammar, names bound inside `output(p)` can now be used in the action and in a later guard, so one parse can yield a value and write a list.
Issue: wrong (I did not look up the I-number in docs/issues.md): the draft's test hands one grammar both text and a `Bytes` while it uses `span`, which `NK1187` refuses, and the file list lacks `parser.nika` and `codegen_expr.nika`
Owner: none
Comment: none
Friction: my first old/new comparison was worthless, since `nikaia lower` prints only a message and writes its `.rs` beside the source; it took about 18 minutes, left 224 stray files in `tests/compiler/tests` that I had to move out, and had to be repeated
Pushed: local 8620b084f1ae3dc6631a76c1828e3b8e21e96d55
Commit: The names in `output(p)` are the action's at build time too (Fixes #6387)
Files: crates/nikaia-compiler/src/check_grammar.nika crates/nikaia-compiler/src/emit_grammar.nika crates/nikaia-compiler/src/emit_pattern.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_grammar.rs crates/nikaia-compiler/src/lowered/emit_grammar.rs crates/nikaia-compiler/src/lowered/emit_pattern.rs crates/nikaia-compiler/src/lowered/parser_generator/lowered.rs crates/nikaia-compiler/src/lowered/parser_generator/lowered/codegen_expr.rs crates/nikaia-compiler/src/lowered/parser_generator/lowered/codegen_output.rs crates/nikaia-compiler/src/lowered/parser_generator/lowered/model.rs crates/nikaia-compiler/src/lowered/parser_generator/lowered/parser.rs crates/nikaia-compiler/src/lowered/parser_generator/lowered/streams.rs docs/specification/20-nikaia-advance.md docs/specification/adr/adr-grammar-syntax-v1.md packages/parser-generator/nikaia.contracts packages/parser-generator/nikaia.derived packages/parser-generator/nikaia.lock packages/parser-generator/nikaia.proofs packages/parser-generator/src/codegen_expr.nika packages/parser-generator/src/codegen_output.nika packages/parser-generator/src/model.nika packages/parser-generator/src/parser.nika packages/parser-generator/src/streams.nika tests/compiler/tests/grammar_output_hands_names_on_in_a_sequence.nika tests/compiler/tests/grammar_output_hands_names_on_in_a_sequence.stdout tests/compiler/tests/grammar_output_hands_on_the_names_in_it.nika tests/compiler/tests/grammar_output_hands_on_the_names_in_it.stdout tests/compiler/tests/grammar_output_at_build_time.nika tests/compiler/tests/grammar_output_at_build_time.stdout
Fixes: #6387

> #6387 is finished in two local commits, `86cb2a7906` and `8620b084f1` (the latter carries `Fixes #6387`). Nothing is pushed.
> 
> **What works now**
> - Names bound inside `output(p)` can be used in the action, in a guard after it, and in a labelled `span(..)` or another `output(..)` around it. Without a label the list is dropped and the names stay.
> - The issue's test prints exactly the six expected lines. The old compiler rejects it with `NK1117`.
> - At build time and at run time the same grammar gives the same number: `3042 3042`.
> 
> **How I checked it**
> - All 213 `grammar_` tests passed in both settings before the first commit. After the second change I re-ran only the six output tests. Clippy and the pre-push checks are green; I did not run the full suite.
> - For grammars without an `output` line, I compared the generated Rust of 222 test programs between the old and new compiler: all byte-identical.
> 
> **Built differently from the draft**
> - **Test program:** the `Bytes` entry in the issue's test now has its own grammar. A grammar that uses `span` can't be given both text and `Bytes` (`NK1187`).
> - **Equal names:** if a name inside equals the label, the inner one wins, as the checker already had it.
> - **Guards in a repeated sequence:** these can also read the names, e.g. `(output(n:N) if(n < 5) ";")+`. The draft didn't cover that.
> - **Rule named `output`:** it still takes precedence over the built-in.
> - **Extra test:** `grammar_output_hands_names_on_in_a_sequence` covers these cases, plus cuts, nested repeats and streams.
> - **Extra file:** `parser.nika` in the parser generator also changed, though the issue doesn't name it. It now notes whether a grammar has an `output` line.
> 
> **Found: defects that were there before (not fixed)**
> 
> I saw all four on the old compiler, before this change:
> - Found: `(s:text(d:N) if(d < 5) ";")+` ends in an internal compiler error (`NK1343`, `d` not found).
> - Found: `s:text(s:N ",")` with an `i64` result also ends in `NK1343` (mismatched types).
> - Found: `s:span(d:N) if(d < 5)` is refused with `NK1117`; the guard doesn't see `d`.
> - Found: `s:(text(d:N)) if(d < 5)` is refused the same way.
> 
> Under the 4-Augen-Prinzip, a second person should review the changes, including the additions to the specification and the ADR, before they are merged. This does not apply to Geschäftsführung.
