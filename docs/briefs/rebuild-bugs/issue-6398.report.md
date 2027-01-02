Result: done
Tests: the new test `grammar_a_guard_reads_a_name_bound_inside_span` failed on the old compiler with `NK1117` and passes now, moved into `tests/` by `nikaia test --known`; 72 related `tests/compiler` programs (filters `grammar_a_guard`, `span`, `binds`, `grammar_guard`, `grammar_here`, `lowered_digest_names_its_set`) pass with `--both-settings`; second `lower-std` changed nothing; full suite not run
Gate: green (pre-push with 1617 expectation tests, and clippy); `scripts/unproved.nika` not run, the change adds no index, slice or division
Deviation: added a clause to the `span(p)` row of Part II 10.8, because it did not say a guard reads these names; reworded the moved test's first line, which still called it a known defect; made the specification edit with a throwaway Python snippet, not committed
Found: a labelled span inside a repeat or a choice does not compile, even without a guard: `entry rule one -> String = (s:span(digit) ",")+ -> { "ok" }` gives `error[NK1343]: Internal compiler error.` with `Rustc output: cannot find value `s` in this scope.`; since this fix, `(s:span("<" d:i64 ">") if(d < 5))+` gives `NK1343` too, for `d` and `s`, where a guard on `d` was refused with `NK1117` before
Found: a guard on a name inside `text(..)` within a repeat or a choice does not compile: with `rule N -> i64 = d:digit+ -> { 3 }`, `entry rule one -> String = (s:text("<" d:N ">") if(d < 5))+ -> { "ok" }` gives `error[NK1343]: Internal compiler error.`
Found: a guard that reads the span's own text does not compile: `entry rule one -> String = s:span(d:digit) if(s.text() == "1") -> { "ok" }` gives `error[NK1343]: Internal compiler error.`, while `if(s.start < s.end)` works
Needs: none
Changelog: A guard after a labelled `span(..)` in a grammar reads the names bound inside it, as in `s:span(d:N) if(d < 5)`.
Issue: complete
Owner: none
Comment: none
Friction: none
Pushed: local c2ffc46149482035479e72690e3722eaa1ab45f1
Commit: A guard reads a name bound inside a labelled `span(..)` (Fixes #6398)
Files: tests/compiler/tests/known/grammar_a_guard_reads_a_name_bound_inside_span.nika tests/compiler/tests/known/grammar_a_guard_reads_a_name_bound_inside_span.stdout crates/nikaia-compiler/src/check_grammar.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_grammar.rs docs/specification/20-nikaia-advance.md tests/compiler/tests/grammar_a_guard_reads_a_name_bound_inside_span.nika tests/compiler/tests/grammar_a_guard_reads_a_name_bound_inside_span.stdout
Fixes: #6398

> `s:span(d:N) if(d < 5)` now works: a guard can read a name bound inside a labelled `span(..)`. Nothing from #6398 is left to build, and it's committed locally as c2ffc46149 (`Fixes #6398`), not pushed.
> 
> **Cause:** when checking what a guard can see, the compiler passed on names bound inside `text(..)` and `bytes(..)`, but not inside a labelled `span(..)`. The action could already read them. The fix is in `grammar_values` in `check_grammar.nika`, and the generated code for guards needed no change. A rule's value (`Less(d)`) and a repeat count (`"x"{d}`) after the span can now read those names too.
> 
> **Checks**
> - **New test:** I committed it first as a known defect (91ee6c7e17). It failed with `NK1117` on the old compiler, passes now, and `nikaia test --known` moved it into `tests/`. It covers one and several elements, a nested span, `text(..)` inside a span, and `Bytes` input.
> - **Other checks:** 72 related tests pass under both settings, and clippy and pre-push are green, including its 1617 expectation tests.
> 
> **Beyond the issue:** I added a clause to the `span(p)` row in Part II 10.8 saying a guard can read these names. That wording should get a second person's review (4-Augen-Prinzip).
> 
> **Unchanged:** an unlabelled `span(d:N)` and a label on a grouped span, `s:(span(d:N))`, still keep `d` from the guard. An unlabelled span's names are out of the action's scope too, and the specification says what a group binds stays inside it.
> 
> **Other defects I saw, not fixed**
> 
> These all end in `NK1343` (internal compiler error) and already fail on the old compiler:
> - **A labelled span inside a repeat or a choice, even without a guard:** rustc reports `cannot find value s`.
>   ```nika
>   entry rule one -> String = (s:span(digit) ",")+ -> { "ok" }
>   ```
>   With a guard on an inner name, such as `(s:span("<" d:i64 ">") if(d < 5))+`, the old compiler said `NK1117`. It now reaches this same internal error.
> - **A guard on a name inside `text(..)`, within a repeat or a choice:**
>   ```nika
>   rule N -> i64 = d:digit+ -> { 3 }
>   entry rule one -> String = (s:text("<" d:N ">") if(d < 5))+ -> { "ok" }
>   ```
> - **A guard that reads the span's own text:** `if(s.start < s.end)` works, but this doesn't.
>   ```nika
>   entry rule one -> String = s:span(d:digit) if(s.text() == "1") -> { "ok" }
>   ```
