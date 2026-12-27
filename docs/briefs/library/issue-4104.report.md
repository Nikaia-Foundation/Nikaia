Result: done
Tests: `nikaia test --known --filter a_sync_function_expands_a_grammar_with_the_parser_generator` failed on the unfixed package (NK2202) and passed after the fix, which moved it into `tests/`; `nikaia test --both-settings` on it and `grammar_move_leaves_no_rule_behind`: 2 passed, 0 failed; `nikaia test` in `packages/parser-generator`: 12 passed, 0 failed; `compare.sh` and `transplant.sh` not run, as only declarations changed
Gate: green
Deviation: `with_plain_calls` says `sync`, not `sync(f)`, because its parameter is already typed `fn(mut Codegen) -> T sync` and `sync(f)` would make it an `async fn`; `parse_grammar` is declared `sync` too, since `grammar_impl` calls it and a caller working in steps needs it; below the entry points only the functions the issue's Found lists are declared, the rest stay inferred
Found: `error.message()` in a `catch` costs a function its inferred `sync`, against Part III 13.5 (an error's `message` is promised by the trait): with `pub fn high(n: i64) -> i64 throws { let r = low(n) catch { throw Bad { message: f"{error.message()}; no" } } return r }` (`low` throws the struct `Bad`, which has `impl Error`), `fn user(n: i64) -> i64 sync throws { return high(n) }` draws "error[NK2202]: `user` is `sync`, but it calls `high`, which can pause."; with `{error}` instead, or `sync` written on `high`, it runs and prints 2; cause not traced
Needs: none
Changelog: The package `parser_generator` declares `sync` on `tokens`, `macro_blocks`, `parse_grammar`, `validate`, `generate_rust` and `grammar_impl`, so a `sync` function of another package can call them.
Issue: wrong I7: the Decision asks for `with_plain_calls` to take `sync(f)`, but in this repository its parameter is already typed `sync`, so a plain `sync` is what fits
Owner: none
Comment: #3925, `parser_generator`'s entry points now declare `sync`, so the compiler's `sync` emitter can call them; `validate` still writes `warning: Unused rule: '…'` to standard error with `eprintln`
Friction: none
Pushed: local deb360622cc908259e1b2f03782359f16aa60c69
Commit: parser-generator: the entry points promise `sync` (#4104)
Files: tests/compiler/tests/known/a_sync_function_expands_a_grammar_with_the_parser_generator.nika tests/compiler/tests/known/a_sync_function_expands_a_grammar_with_the_parser_generator.stdout packages/parser-generator/nikaia.contracts packages/parser-generator/nikaia.derived packages/parser-generator/nikaia.lock packages/parser-generator/src/codegen.nika packages/parser-generator/src/codegen_rule.nika packages/parser-generator/src/codegen_stream.nika packages/parser-generator/src/frame.nika packages/parser-generator/src/main.nika packages/parser-generator/src/parser.nika packages/parser-generator/src/rust.nika packages/parser-generator/src/validator.nika tests/compiler/tests/a_sync_function_expands_a_grammar_with_the_parser_generator.nika tests/compiler/tests/a_sync_function_expands_a_grammar_with_the_parser_generator.stdout
Fixes: #4104

> A `sync` function in another package can now call the parser generator, so winnow-grammar's Nikaia port promises no sync on its entry points (#4104) is finished. The commit with `Fixes #4104` is local and not pushed.
> 
> **What works now**
> - The issue's probe was still refused on today's `develop`, with NK2202 at `tokens`, `macro_blocks` and `grammar_impl`. It now builds and prints `refused: Indirect left recursion detected (unsupported): a -> b -> a`, as the issue asks.
> - I declared `sync` on `tokens`, `macro_blocks`, `validate`, `generate_rust` and `grammar_impl`, and on the functions the issue lists below them. The compiler accepted every one.
> 
> **How I checked it**
> - The new test is `a_sync_function_expands_a_grammar_with_the_parser_generator`. It builds a scratch package whose `sync` functions call the generator, both through `grammar_impl` and step by step.
> - I committed it first as a known defect. It failed on the unfixed package, and `nikaia test --known` then moved it into `tests/`.
> - It passes under both settings, as does `grammar_move_leaves_no_rule_behind`. The package's own 12 tests and the pre-push checks are green.
> - I did not run `compare.sh`, because only declarations changed. No Rust was written and the compiler was not rebuilt.
> 
> **Built differently from the issue**
> - `with_plain_calls` says `sync`, not `sync(f)`. Its parameter is already typed `fn(mut Codegen) -> T sync`, so the lambda can never pause. `sync(f)` would only have made it an `async fn`.
> - I also declared `parse_grammar`, which `grammar_impl` calls and a caller working in steps needs.
> - The package's other `pub` functions stay undeclared, and its build still ends with a note listing 216 of them.
> 
> **Something else that is broken**
> 
> Calling `error.message()` inside a `catch` makes the compiler treat the function as able to pause. Part III 13.5 says an error's `message` is promised never to pause. This is probably why `frame_attr`, and through it `validate` and `grammar_impl`, were reported as "can pause".
> 
> ```nika
> struct Bad { message: String }
> impl Error for Bad { fn message(ref self) -> String { return self.message.clone() } }
> fn low(n: i64) -> i64 throws {
>   if n > 3 { throw Bad { message: "big" } }
>   return n
> }
> pub fn high(n: i64) -> i64 throws {
>   let r = low(n) catch {
>     throw Bad { message: f"{error.message()}; no" }
>   }
>   return r
> }
> fn user(n: i64) -> i64 sync throws { return high(n) }
> fn main() throws { println(user(2)) }
> ```
> 
> This gives `NK2202: user is sync, but it calls high, which can pause`, where it should print `2`. It does print `2` with `{error}` in place of `{error.message()}`, or with `sync` written on `high`. I did not look for the cause in the compiler. It did not block this work, because a declared `sync` is accepted.
