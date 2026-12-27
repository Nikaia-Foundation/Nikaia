Result: done
Tests: on the final build with `--both-settings`, `stack_report_seen`, `stack_report`, `stack_report_parts`, `stack_report_parts_pushed`, `terminates_report` and `the_first_element_past_a_jump_is_lent_as_it_is` all passed; the 28 `past_a_jump`/`past_the_jump` tests passed one build earlier, before a last change to `recursion_seen.nika` only; both new tests fail on the unfixed compiler; `--stack` E count before and after: parser-generator 80 to 77, yaml 6 to 6, toml 0 to 0, json 0 to 0; the full suite was not run, and `b1b10e1ff3` was lowered on its own but not built or tested on its own
Gate: green
Deviation: a list of seen names may `pop` what the same function pushed, though the issue says nothing may be taken out, because `ends_exact` does this and *Done when* asks that it is no longer E; the logic is in a new file `recursion_seen.nika`; a compiler defect that blocked the work (NK1343 on `show(ps.first() ?? return 0)`) was fixed first in its own commit `b1b10e1ff3`
Found: a tuple element handed on past a jump ends in NK1343 (seen on the unfixed compiler, not tried again after `b1b10e1ff3`): `fn pair(p: (String, i64)) -> i64 { return p.1 }` with `pair(ts.get(0) ?? return 0)` or `pair(ts.first() ?? return 0)`, `ts: Vec[(String, i64)]` filled from literals
Found: `one.get(0) ?? other.first() ?? return -1` over two `Vec[Part]`, handed to a parameter that only reads, is falsely refused with NK1185 "the left is a view of the `Part` in the map, the fallback a value of its own" (seen on the unfixed compiler, not tried again after `b1b10e1ff3`)
Found: `find_cycles_dfs`, `exact_tail`, `seq_tail`, `literal_only` and `literal_seq` in packages/parser-generator are still E with "no measure found"; the first checks `!visited.contains(v)` at the call and inserts in the callee, the last two check inside a helper function
Needs: none
Changelog: `nikaia check --stack` now finds a measure (class D) for a recursion that keeps the names it has seen, and a list's `first()` or `last()` followed by `?? return` can be handed to a function that only reads it.
Issue: wrong, the I-number not looked up: item 1 says the function takes nothing out of the set, while *Done when* needs `ends_exact`, which does `seen.push(name)` and later `seen.pop()`
Owner: none
Comment: #4786, 46 of parser-generator's 77 remaining E go directly through the function value `Codegen::with_covering::f` ("a method's callers are not followed"), 26 have no measure, and 5 of yaml's 6 are the unknown call `.into_either()`
Friction: bootstrapping the compiler past the NK1343 defect that the new file itself ran into, and splitting the work into two commits, since each needs its own `LOWERED_DIGEST`
Pushed: local 14b5e4edf353c6f96f9fb9fa7e4192692c0b4ec9
Commit: A recursion that keeps the names it has seen has a measure (Fixes #5582)
Files: crates/nikaia-compiler/src/check_references.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_references.rs tests/compiler/tests/the_first_element_past_a_jump_is_lent_as_it_is.nika tests/compiler/tests/the_first_element_past_a_jump_is_lent_as_it_is.stdout crates/nikaia-compiler/src/lowered/recursion.rs crates/nikaia-compiler/src/lowered/recursion_parts.rs crates/nikaia-compiler/src/lowered/recursion_seen.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/recursion.nika crates/nikaia-compiler/src/recursion_parts.nika crates/nikaia-compiler/src/recursion_seen.nika tests/compiler/tests/stack_report_seen.nika tests/compiler/tests/stack_report_seen.stdout

> "A recursion that keeps a set of the names it has seen is called without a measure" (#5582) is finished. It is in two local commits, `b1b10e1ff3` and `14b5e4edf3`; nothing is pushed.
> 
> ## What works now
> `nikaia check --stack` gives class D to a recursion that adds an unseen name on each way round, where every name comes out of a value handed round. The names may be in a set, a list or a map. The issue's probe now reads: ``linear: each way round adds a name to `seen`, all from `rules` ``.
> 
> It also covers the pair from item 3: each way round adds a name, or keeps the names and goes into a part of a value. Whole numbers count as names too, if they come out of lists of numbers.
> 
> - **New test:** `stack_report_seen` has 7 functions that become D and 12 counter-examples that stay E. Among those are your three (`remove` on the way back, a fresh set, `f"{name}x"`), a cleared set, a helper that empties the set, and a check of the wrong name.
> - **Checks:** the test fails on the unfixed compiler. It and the neighbouring report tests pass in both settings. Clippy, the pre-push checks, the warnings count and the count of unproved indices are green.
> 
> ## Measured again
> 
> | Package | E before | E after |
> |---|---|---|
> | parser-generator | 80 | 77 |
> | yaml | 6 | 6 |
> | toml | 0 | 0 |
> | json | 0 | 0 |
> 
> - **No longer E:** `ends_exact`, `seq_ends_exact` and `stream_reaches_fold`.
> - **Next most common reason:** in parser-generator, 51 of the 77 go through an unknown function value, 46 of them directly through `Codegen::with_covering::f` ("a method's callers are not followed"). The other 26 have no measure. In yaml, 5 of the 6 are the unknown call `.into_either()`.
> 
> ## Built otherwise than the issue says
> - **Taking out of a list:** the issue says nothing may be taken out. A list may now `pop` what the same function pushed, because `ends_exact` does exactly that. Any other removal keeps it E.
> - **New file:** the logic is in `recursion_seen.nika`, called from the two files the issue names. `recursion_stack.nika` did not need changing.
> 
> ## A compiler defect fixed on the way
> `show(ps.first() ?? return 0)` ended in the internal error NK1343 when `show` only reads its argument. So did `last`, and `ps.get(0) ?? { return 0 }` with a block. This has its own commit and test.
> 
> ## Still E, though they do end
> - **`find_cycles_dfs`:** it checks the name at the call but inserts it in the callee.
> - **`literal_only`, `literal_seq`:** the check is inside a helper function.
> - **`exact_tail`, `seq_tail`:** not covered either.
> 
> ## Also broken, not touched
> - **Tuple element:** handing one on past a jump ends in NK1343, with `get` and with `first`:
>   ```nika
>   fn pair(p: (String, i64)) -> i64 { return p.1 }
>   fn f(ts: Vec[(String, i64)]) -> i64 { return pair(ts.get(0) ?? return 0) }
>   // called with f([("a", 4)])
>   ```
> - **`get` and `first` in one chain:** this is refused with NK1185 as "a view" beside "a value of its own", though both are views. I saw this before the fix above and did not try it again after:
>   ```nika
>   return shown(one.get(0) ?? other.first() ?? return -1, 0)
>   ```
Supervisor: 2026-12-27: auto-accepted (Result/Deviation as written)
