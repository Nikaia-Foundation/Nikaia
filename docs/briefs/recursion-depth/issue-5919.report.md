Result: done
Tests: `stack_report` (8 passed) and `terminates` (1 passed) with `--both-settings` after the last commit; filter `recursion` (16 passed) with the final binary in one setting; for the map fix the filters taken_out, remove, lookup, kept_in, _keep_ and pop all passed; on the unfixed compiler `stack_report`, `stack_report_through_a_helper`, `stack_report_a_name_bound_by_its_own_call`, `stack_report_text_of_either_kind` and `a_key_taken_out_of_a_map_and_inserted_again_is_given_away` fail, and `stack_report_parts_pushed` passes there because only its cases were missing; E counts before and after: json 0 and 0, toml 0 and 0, yaml 6 and 2, parser-generator 72 and 59
Gate: green
Deviation: the steps were committed in another order (test cases, two small fixes, main change last); 7a3d1ea6 and b88bae6d were lowered with the final binary but not built and tested on their own; two defects outside the list were fixed as their own commits (4565d6c4 a key taken out of a map, 7a3d1ea6 a function called in the `let` of its own name); the expected output of `stack_report` changed because a published helper that only calls its parameter is now A, and a published helper that keeps its code was added there and stays E; "no more work in an ordinary build" was concluded from the only caller of the new analysis, not measured
Found: yaml's `walk` is E although it only goes into parts: `src/main.nika:3177: E `walk`: no measure found`; with `else => out.push(leaf_event(n, ds))` replaced by `else => out.push(bare(EventKind::MappingEnd, n.end, n.end))` it is `D `walk`: linear: each way round goes into a part of `n`, a `Node``; small copies of the pattern were all D
Found: `scripts/warnings.nika` said "warnings green" with every count 0 on a `recursion_code.nika` that had the type error NK1102 (`graph.open.get(place) != REC_NOT_FOLLOWED`, a nullable text compared with a text), so nothing had been checked
Needs: none
Changelog: `nikaia check --stack` now finds the measure of a recursion that runs through a helper which only calls the lambda it is handed, and names in the helper's row whose code it runs.
Issue: wrong I-number not looked up in docs/issues.md | the issue gives 77 functions of parser-generator in E and 46 as the rest, measured before the change were 72; it says `into_either()` is the only cause of 5 of yaml's 6 functions, it was 4, since `walk` has a second cause; its limit to compiler files leaves the `--stack` paragraph of Part III 14.1 without the helper rule
Owner: none
Comment: #4786, a recursion through a helper that only calls its lambda now has a measure; 59 functions of parser-generator stay in E, 38 of them in the `Codegen` cycle, where `inline_template_call` generates from a copied rule with its patterns replaced, and 13 in `parser.nika`, which move a position forward in a stream (causes read from the code, not probed one by one)
Friction: the full warnings census in pre-push, about 5 minutes for each commit that touches the compiler, and a lowering of about 2.5 minutes for each intermediate commit
Pushed: local 0c8f29c10d428b4ba4a435221a53fecfbe4cb997
Commit: A recursion through a helper that takes code has its measure (Fixes #5919)
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs tests/compiler/tests/a_key_taken_out_of_a_map_and_inserted_again_is_given_away.nika tests/compiler/tests/a_key_taken_out_of_a_map_and_inserted_again_is_given_away.stdout tests/compiler/tests/stack_report_parts_pushed.nika tests/compiler/tests/stack_report_parts_pushed.stdout crates/nikaia-compiler/src/lowered/recursion.rs crates/nikaia-compiler/src/recursion.nika tests/compiler/tests/stack_report_a_name_bound_by_its_own_call.nika tests/compiler/tests/stack_report_a_name_bound_by_its_own_call.stdout tests/compiler/tests/stack_report_text_of_either_kind.nika tests/compiler/tests/stack_report_text_of_either_kind.stdout crates/nikaia-compiler/src/lowered/recursion_code.rs crates/nikaia-compiler/src/lowered/recursion_parts.rs crates/nikaia-compiler/src/lowered/recursion_stack.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/recursion_code.nika crates/nikaia-compiler/src/recursion_parts.nika crates/nikaia-compiler/src/recursion_stack.nika tests/compiler/tests/stack_report.nika tests/compiler/tests/stack_report.stdout tests/compiler/tests/stack_report_through_a_helper.nika tests/compiler/tests/stack_report_through_a_helper.stdout

> "A recursion through a helper that takes code is called without a measure although the lambda goes into a part" (#5919) is finished, in five local commits, not pushed. The last one says `Fixes #5919`.
> 
> **What works now**
> - **The probe:** `Walk::sum` and `Walk::within` are both D, and so are their free-function forms. My free-function scratch file shows `within` as E only because a counter-example, `whole`, also uses it. In the new test, where each case has its own helper, it is D.
> - **How a helper is judged:** if it only calls its code parameter, the lambda's calls count as calls of the function that wrote it. The helper takes the class of the recursion it runs, and its row says so ("it runs the code of `Walk::sum`").
> - **What stays E:**
>   - a lambda that hands on the whole value, or goes on with what the helper gives it
>   - code kept in a field
>   - a helper that calls the recursion itself
>   - a helper that hands the code to itself
>   - code from a variable that is not known
> - **`into_either()`** and the similar calls the compiler writes itself count as calling nothing.
> - **`remove` and `swap_remove`** now have test cases.
> 
> **How I checked it:** the `stack_report` and `terminates` tests pass in both settings, and clippy and pre-push are green. The four tests with changed behaviour fail on the unfixed compiler. The `remove`/`swap_remove` cases pass on it too, because only the tests were missing. The new analysis runs only for `--terminates` and `--stack`; I saw that from its only caller and did not measure build work.
> 
> **Functions in E**
> 
> | Package | Before | After |
> | :--- | ---: | ---: |
> | json | 0 | 0 |
> | toml | 0 | 0 |
> | yaml | 6 | 2 |
> | parser-generator | 72 | 59 |
> 
> The issue speaks of 77 and 46 for parser-generator; I measured 72 before. No function there names `Codegen::with_covering::f` any more, and none is left with an unknown call. I sorted the 59 that remain by reading some of the code, not by probing each one:
> - **38 in the large `Codegen` cycle**, counting `with_covering`. `inline_template_call` generates from a copied rule with its patterns replaced, which is not a part of the value.
> - **13 in `parser.nika`** (10 around `parse_argument`, 3 around `type_at`), plus `Lexer::list` and `Lexer::template`. They move a position forward in a stream.
> - **`rule_literals`/`collect_literals` and `fixed_element`/`inlined_rule`** look rules up by name.
> - **`stream_level`** counts `j + 1` up to a length.
> - **`alt_of`** recurses on a shorter list it has just built.
> - **`names`** reads a text into new tokens and searches those.
> 
> **Different from the issue**
> - **yaml:** four functions, not five, had `into_either()` as their only cause. `walk` had a second one.
> - **Functions handed by name stay E:** only lambdas are judged where they are written.
> - **Published helpers:** one that only calls its parameter is now A instead of E, so I changed the expected output of `stack_report`. I also added a published helper there that keeps its code and stays E.
> 
> **Two compiler defects fixed on the way**, each with its own test and commit:
> - In `let doc = doc(3)`, `--stack` took the call for an unknown function value.
> - A key taken out of a map and inserted again was lowered to Rust that did not compile.
> 
> **Found, not fixed**
> - **yaml's `walk` (`packages/yaml/src/main.nika:3177`) is E although it only goes into parts.** The cause is in its last arm, `else => out.push(leaf_event(n, ds))`: with another call there, it is D. My small copies of the pattern were all D, so I have no short example.
> - **`scripts/warnings.nika` reported "warnings green"** with all counts 0 on a file with a type error (NK1102: a nullable text compared with a text, `graph.open.get(place) != REC_NOT_FOLLOWED`). Nothing had been checked.
> - **Part III 14.1 (`--stack`) does not yet mention the helper rule.** I left it because the issue allows only compiler files.
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
