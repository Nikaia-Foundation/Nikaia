Result: done
Tests: `grammar_a_guard_in_a_repeat_reads_a_name_bound_inside_text` failed on the old compiler (NK1343) and was moved into `tests/` by `nikaia test --known`; 306 tests (filters grammar, stream, dsl, parser, for_over) pass with `--both-settings`; the 12 tests of `packages/parser-generator/cli` pass; for the loop-head fix 64 tests pass and its test failed on `$NIKAIA_OLD`; clippy exit 0; `transplant.sh` and `compare.sh` not run, they need a winnow-grammar checkout
Gate: green
Deviation: also fixed, in the same code, a rule's value and a repetition bound that read a name bound before them in a group (`(d:N "x"{d} ";")+`), because the checker accepts them by the same scope rule; fixed a second defect as its own commit ("A nested `for` head over an enumerated `zip` lends each name its side lends"), because it blocked the generator code; amended the message of my own unpushed known-defect commit to add the attribution lines
Found: a labelled `span(..)` below a repeat fails without any guard: `entry rule all -> i64 = (s:span(N) ";")+ eof -> { 7 }` gives `error[NK1343]: Internal compiler error.` with "cannot find value `s` in this scope"; `(s:span(d:N) if(d < 5) ";")+` therefore still fails
Found: a labelled `bytes(..)` below a repeat fails without any guard: `entry rule all -> i64 = (s:bytes(N) ";")+ eof -> { 7 }` gives `error[NK1343]: Internal compiler error.` with "cannot find value `s` in this scope"; cause suspected, not traced: the action's prelude takes up names bound below a repeat (`emit_bytes_bindings`, and `emit_span_bindings` for `span`, in `emit_grammar.nika`)
Found: a group as the item of `list` fails: `entry rule all -> i64 = rs:list((d:N if(d < 5)), ";") any* eof -> { 7 }` gives `error[NK1343]: Internal compiler error.` with "cannot find type `T` in this scope"
Found: a `@stream` walk over `io::Stream::stdin()` panics on a row that does not match: `rule row = h:alpha1 ("<" digit+ ">")+ ";" -> { emit Item { word: f"{h}" } }` with the input `a<1><2>;b<3>;c<x>;` prints `a`, `b`, then "emit through the context itself while an `_each` parse runs: the value would be lost" (`context.rs:317`), on the old compiler too
Found: `nikaia fmt` breaks a rule line over 100 columns between a group's `)` and its `+`: `… if(d < 5 && t != "a1"))` and on the next line `+ eof -> { 5 }`
Needs: none
Changelog: In a repeated group or a choice of a grammar, a guard, a rule's value and a repetition bound read the names bound before them, those inside a `text(..)` too: `(s:text(d:N) if(d < 5) ";")+`.
Issue: complete
Owner: none
Comment: #6387, `generate_sequence_parser` now binds labels and spans through `reads_a_label` and the method `Codegen::seq_bound` (`guard_reads_a_label` and the free `seq_bound` are gone), so its draft patch for `codegen_expr.nika` may need adapting; below a repeat the names inside `output(p)` need the same treatment as `emit_reads_inside_a_text` gives `text(..)`
Friction: two extra build cycles: one because `lower-std` accepted generator code that rustc refused, one because `lower-std` accepted a use after a keep that only the package check refused (NK2105)
Pushed: local 9bee2530b84975c6efea87518a380bdbde243456
Commit: A guard in a repeated group reads a name bound inside `text(..)` (Fixes #6396)
Files: tests/compiler/tests/known/grammar_a_guard_in_a_repeat_reads_a_name_bound_inside_text.nika tests/compiler/tests/known/grammar_a_guard_in_a_repeat_reads_a_name_bound_inside_text.stdout crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs tests/compiler/tests/for_over_enumerated_zip_lends_each_side.nika tests/compiler/tests/for_over_enumerated_zip_lends_each_side.stdout crates/nikaia-compiler/src/emit_grammar.nika crates/nikaia-compiler/src/emit_pattern.nika crates/nikaia-compiler/src/lowered/emit_grammar.rs crates/nikaia-compiler/src/lowered/emit_pattern.rs crates/nikaia-compiler/src/lowered/parser_generator/lowered.rs crates/nikaia-compiler/src/lowered/parser_generator/lowered/codegen_expr.rs crates/nikaia-compiler/src/nikaia.proofs packages/parser-generator/cli/nikaia.contracts packages/parser-generator/cli/nikaia.lock packages/parser-generator/nikaia.contracts packages/parser-generator/nikaia.derived packages/parser-generator/nikaia.lock packages/parser-generator/nikaia.proofs packages/parser-generator/src/codegen_expr.nika tests/compiler/tests/grammar_a_guard_in_a_repeat_reads_a_name_bound_inside_text.nika tests/compiler/tests/grammar_a_guard_in_a_repeat_reads_a_name_bound_inside_text.stdout
Fixes: #6396

> `(s:text(d:N) if(d < 5) ";")+` now compiles and runs, so #6396 is finished. Three commits are local and nothing is pushed; the last one carries `Fixes #6396`.
> 
> **What works now**
> - Inside a repeated group or a choice, a guard can read names bound inside `text(..)`. This also holds for an unlabelled `bytes(..)`, for text and `Bytes` input, in a `@stream`, and at build time.
> - A rule's value and a repetition bound can now read names bound earlier in the group too, e.g. `(d:N "x"{d} ";")+`. These failed the same way and go through the same code.
> 
> **Cause:** below a repeat or a choice, the emitter left `text(d:N)` to the parser generator, which drops the names inside it. The fix is in `emit_pattern.nika` and the generator's `codegen_expr.nika`.
> 
> **How I checked it**
> - The new test failed on the old compiler. `nikaia test --known` then moved it into `tests/`.
> - 306 grammar, stream and related tests pass in both settings, as do the generator's 12 tests. Pre-push is green with its 1617 expectation tests, and clippy is clean.
> - I did not run `transplant.sh` or `compare.sh`, which need a winnow-grammar checkout.
> 
> **Second defect, fixed in its own commit:** a `match` on an optional name from a nested `for` head over `zip(..).enumerate()` ended in an internal compiler error. It blocked my code. The test is `for_over_enumerated_zip_lends_each_side`.
> 
> **Still broken, not touched**
> - **Labelled `span(..)` or `bytes(..)` in a repeat:** this fails even without a guard, with "cannot find value `s`". So `(s:span(d:N) if(d < 5) ";")+` still fails, and so does the `s:bytes(..)` form.
>   ```nika
>   entry rule all -> i64 = (s:span(N) ";")+ eof -> { 7 }
>   ```
> - **A group as the item of `list`:** "cannot find type `T`".
>   ```nika
>   entry rule all -> i64 = rs:list((d:N if(d < 5)), ";") any* eof -> { 7 }
>   ```
> - **A `@stream` walk over standard input:** it panics on a row that does not match ("emit through the context itself while an `_each` parse runs"). The input `a<1><2>;b<3>;c<x>;` shows it, on the old compiler too:
>   ```nika
>   @stream entry rule rows -> Item = row*
>   rule row = h:alpha1 ("<" digit+ ">")+ ";" -> { emit Item { word: f"{h}" } }
>   // for r in G::rows(io::Stream::stdin()) { … }
>   ```
> - **`nikaia fmt`:** it breaks a long rule line between a group's `)` and its `+`.
> 
> #6112 and #6018 are different defects, so neither covers this one.
> 
> Under the Mages four-eyes rule, please have a second person review this before it is pushed.
