Result: done
Tests: `nikaia test --both-settings --project tests/compiler` with filters `grammar_`, `check_tree`, `call_spread_beside`, `lowered_digest_names`: 204 passed, 0 failed; filter `grammar_a_value_` (with the new tests): 4 passed; `packages/toml`: 3 passed; the issue's probe prints `1` with no warning; the known defect was moved into `tests/` by `nikaia test --known`; the stream and fold program gave 7 false warnings on `$NIKAIA_OLD` and none now
Gate: green
Deviation: beyond the issue's probe, two more tests were added (a value no arm reads keeps its warning; `@stream`, emitting entries and folds); four lines of new Rust in `crates/nikaia/src/parser/mod.rs` give the new field `read_elsewhere` its empty value, because the Rust parser builds `GrammarRule` with every field written out
Found: a fold over a rule that takes a type is refused with a message that does not fit: `entry rule total[T](lax: bool) -> i64 = n:fold(Item[T](lax), 0, fn(n, _) { n + 1 }) eof -> { n }` gives "error: `fold` takes three arguments." though three are given; `FoldSpec` in `ast.nika` has no field for the rule's types; whether an ADR refuses the form was not checked
Needs: none
Changelog: A grammar rule that takes a type no longer warns that a value is unused when only another arm of its `match T::kind` reads it.
Issue: complete
Owner: none
Comment: none
Friction: broad searches and long file prints before the first edit, most of them of code the fix did not need
Pushed: local 052a684b32488ab859fbbe3b1261d5073db3cb43
Commit: A rule's copy per type does not warn of a value only the arms it drops read
Files: tests/compiler/tests/known/grammar_a_value_read_only_in_other_arms_of_a_kind_is_not_unused.nika tests/compiler/tests/known/grammar_a_value_read_only_in_other_arms_of_a_kind_is_not_unused.stderr tests/compiler/tests/known/grammar_a_value_read_only_in_other_arms_of_a_kind_is_not_unused.stdout crates/nikaia-compiler/src/ast.nika crates/nikaia-compiler/src/check_tree.nika crates/nikaia-compiler/src/emit_grammar.nika crates/nikaia-compiler/src/emit_pattern.nika crates/nikaia-compiler/src/grammar_types.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/ast.rs crates/nikaia-compiler/src/lowered/emit_grammar.rs crates/nikaia-compiler/src/lowered/emit_pattern.rs crates/nikaia-compiler/src/lowered/grammar_types.rs crates/nikaia-compiler/src/lowered/node_numbers.rs crates/nikaia-compiler/src/lowered/parser_grammar.rs crates/nikaia-compiler/src/node_numbers.nika crates/nikaia-compiler/src/parser_grammar.nika crates/nikaia/src/parser/mod.rs tests/compiler/tests/grammar_a_value_no_arm_of_a_kind_reads_is_unused.nika tests/compiler/tests/grammar_a_value_no_arm_of_a_kind_reads_is_unused.stderr tests/compiler/tests/grammar_a_value_no_arm_of_a_kind_reads_is_unused.stdout tests/compiler/tests/grammar_a_value_read_only_in_other_arms_of_a_kind_is_not_unused.nika tests/compiler/tests/grammar_a_value_read_only_in_other_arms_of_a_kind_is_not_unused.stderr tests/compiler/tests/grammar_a_value_read_only_in_other_arms_of_a_kind_is_not_unused.stdout tests/compiler/tests/grammar_a_value_unread_by_a_copy_in_a_stream_and_a_fold.nika tests/compiler/tests/grammar_a_value_unread_by_a_copy_in_a_stream_and_a_fold.stderr tests/compiler/tests/grammar_a_value_unread_by_a_copy_in_a_stream_and_a_fold.stdout
Fixes: #5753

> The false warning is gone: a grammar rule's value that only some arms of `match T::kind` read is no longer reported as unused. The fix is committed locally with `Fixes #5753`, and nothing is left on the issue.
> 
> **Cause:** as the issue suspected. Each type gets its own copy of the rule holding only that type's arm, and rustc judged each copy alone.
> 
> **Fix:** each copy now records which values it leaves unread although the rule as written reads them. The compiler gives those a name starting with `_` in the generated Rust, which rustc never calls unused. A value that no arm reads still gets its warning, the same line already drawn for ordinary functions (#3570).
> 
> **How I checked it:**
> - The issue's probe prints `1` with no warning.
> - The known defect was committed first and moved into `tests/` by `nikaia test --known` after the fix. It covers rules, entries, options, `list` and `members`.
> - Two new tests: one for `@stream` entries, emitting entries and folds (the old compiler gave 7 false warnings there), and one pinning the warning for a value no arm reads.
> - The 204 `tests/compiler` tests I ran (mostly the grammar ones) pass under both settings, as do the 3 in `packages/toml`. Clippy and pre-push are green, including its 1381 expectation tests.
> 
> **New Rust (for #557 / #125):** four lines in `crates/nikaia/src/parser/mod.rs`, which give the new field its empty value where the Rust parser builds a rule.
> 
> **Remaining gap:** if an arm uses a label with the same name as a value it does not read (`lax:digit` beside the value `lax`), I expect that copy to still warn. I haven't tried it.
> 
> **Also seen, not touched:** a fold over a rule that takes a type is refused with a misleading message:
> 
> ```
> grammar S {
>   entry rule total[T](lax: bool) -> i64 = n:fold(Item[T](lax), 0, fn(n, _) { n + 1 }) eof -> { n }
>   rule Item[T](lax: bool) -> T = match T::kind { I64 => d:dec[i64](digit+) ";" -> { d } }
> }
> ```
> 
> It says "`fold` takes three arguments", though three are given. The syntax tree has no place for the types of a fold's rule, so this looks like an unsupported form. I didn't check whether an ADR rules it out.
