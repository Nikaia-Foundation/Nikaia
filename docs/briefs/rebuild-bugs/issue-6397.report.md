Result: done
Tests: `grammar_a_name_bound_twice_is_the_last_one` was refused by the old compiler (NK1104, NK1210), now passes and was moved into `tests/` by `nikaia test --known`; 404 tests (filters grammar, stream, dsl, parser, rule) pass with `--both-settings`, run before the last rebuild, which changed only generated names in `lowered/parser_grammar.rs`; after it 5 tests (filters grammar_a_name_bound, lowered_digest) pass; a further `lower-std` left `lowered.rs` and `parser_grammar.rs` unchanged; clippy finished without an error; `unproved.nika --check` current; the tests of `packages/parser-generator/cli` not run
Gate: green
Deviation: fixed every name bound twice, not only `s:text(s:N ",")`, because the same disagreement made `s:text(d:N ",") s:text(digit ".")` on `4,5.` give `4,` instead of `5.`; added the rule to Part II 10.8, which did not say which binding counts; the fix also makes a labelled `span(..)` or `bytes(..)` below a repeat compile, a Found of the run of #6396
Found: a guard inside a labelled `text(..)` that reads a text bound there fails: `entry rule all -> String = t:text(a:text(d:N ",") if(a == "4,") ";") eof -> { t }` gives `error[NK1343]: Internal compiler error.` with "cannot find value `a` in this scope", on the old compiler too; cause suspected, not traced: `emit_text_run` in `emit_pattern.nika` does not call `emit_texts_a_guard_reads`
Found: a labelled `span(..)` as the first element of a labelled `text(..)` fails: `entry rule all -> String = t:text(s:span(N) ",") eof -> { f"{t}" }` gives `error[NK1343]: Internal compiler error.` with "cannot find value `s` in this scope", on the old compiler too; `t:text("x" s:span(N) ",")` works
Found: a text position cast to a number is accepted by the checker and refused by rustc: `entry rule all -> i64 = "x" s:span(t:N) eof -> { s.start as i64 }` gives `error[NK1343]: Internal compiler error.` with "non-primitive cast: `Pos` as `i64`", on the old compiler too
Needs: none
Changelog: In a grammar a name bound twice is the one bound last, and a label binds after the names inside its pattern: in `s:text(s:N ",")` the action's `s` is the text.
Issue: wrong I5, the Found gave no whole probe: `s:text(s:N ",")` in a rule with an `i64` result fails only where the action reads `s`; with `-> { 7 }` it compiles
Owner: whether the rule added to Part II 10.8 is the wanted one: a name bound twice is the one bound last, a label after the names inside its pattern
Comment: #6387, `emit_last_bound` in `emit_grammar.nika` now decides which binding of a name the action reads, in the order of `bindings_of`; for the names inside `output(p)` both need an arm, and `emit_text_bindings`, `emit_span_bindings` and `emit_bytes_bindings` take its map as a parameter
Friction: the first probe round was lost because `scripts/probe.nika -- --file` refuses a file outside the working directory, so the probes ran again with `nikaia run FILE`
Pushed: local 20037124c7180356fdea463c2ae92af450646fb5
Commit: A name bound twice in a grammar is the one bound last (Fixes #6397)
Files: tests/compiler/tests/known/grammar_a_name_bound_twice_is_the_last_one.nika tests/compiler/tests/known/grammar_a_name_bound_twice_is_the_last_one.stdout crates/nikaia-compiler/src/check_grammar.nika crates/nikaia-compiler/src/emit_grammar.nika crates/nikaia-compiler/src/emit_pattern.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_grammar.rs crates/nikaia-compiler/src/lowered/emit_grammar.rs crates/nikaia-compiler/src/lowered/emit_pattern.rs crates/nikaia-compiler/src/lowered/parser_grammar.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/text_tiers.nika docs/specification/20-nikaia-advance.md tests/compiler/tests/grammar_a_name_bound_twice_is_the_last_one.nika tests/compiler/tests/grammar_a_name_bound_twice_is_the_last_one.stdout
Fixes: #6397

> #6397 is fixed: `s:text(s:N ",")` now compiles, and the action's `s` is the text. The work is in two local commits, nothing pushed: the known-defect test, then the fix, which carries `Fixes #6397`.
> 
> **Cause:** when a grammar binds a name twice, the checker and the generated code disagreed on which binding the action reads. This went beyond the compile error. `s:text(d:N ",") s:text(digit ".")` on `4,5.` compiled and silently gave `4,` instead of `5.`.
> 
> **What works now:**
> - **The rule:** the last binding counts, for guards as for actions. A label binds after the names inside its pattern.
> - **Where it holds:** `text(..)`, `bytes(..)` and labelled `span(..)`, over text input; over `Bytes` the test covers `text(..)` and `bytes(..)`.
> - **Below a repeat or a choice:** a name bound there no longer affects the same name outside it.
> - **Also fixed:** a labelled `span(..)` or `bytes(..)` in a repeat, such as `(s:span(N) ";")+`, which the #6396 run had reported as broken.
> 
> **How I checked it:**
> - The new test was refused by the old compiler. It now passes and was moved into `tests/` by `nikaia test --known`.
> - 404 grammar, stream, dsl, parser and rule tests pass in both settings.
> - Pre-push is green with its 1618 expectation tests, clippy is clean, and a repeated `lower-std` changes nothing.
> 
> **Beyond the issue:** I added one sentence stating the rule to Part II 10.8, because the specification did not say which binding wins. Please check that this is the rule you want.
> 
> #5926 and #5929 concern function values, not grammars, so neither covers this defect.
> 
> **Still broken, not touched** (all three end in NK1343, an internal compiler error):
> - **A guard inside a labelled `text(..)` that reads a text bound there**, "cannot find value `a`":
>   ```nika
>   entry rule all -> String = t:text(a:text(d:N ",") if(a == "4,") ";") eof -> { t }
>   ```
> - **A labelled `span(..)` as the first element of a labelled `text(..)`**, "cannot find value `s`"; with `"x"` before the span it works:
>   ```nika
>   entry rule all -> String = t:text(s:span(N) ",") eof -> { f"{t}" }
>   ```
> - **A text position cast to a number**, which the checker accepts and Rust refuses ("non-primitive cast"):
>   ```nika
>   entry rule all -> i64 = "x" s:span(t:N) eof -> { s.start as i64 }
>   ```
> 
> Under the Mages four-eyes rule, a second person should review this before it is pushed.
