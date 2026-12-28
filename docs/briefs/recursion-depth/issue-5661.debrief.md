(My early turns are known to me only from a summary, so (1) and (2) are from that, without turn counts.)

1. **Cost:** widening the fix from the issue's shape to its siblings (tuples, options, `Array[.., N]`, methods, calls through a code value, loops); then test reruns over one flaky test, and undoing two tool side effects (`fmt` reindented old lines of `check_types.nika`, `test --known` moved the test of #5394).
2. **Looked up:** where a list literal learns its declared type (`a_list_of_code_wanted`, `holds_kept_code`, `check_core_args_list_keeps`, `flow.lambda_expected`), and that `ref Array[T]` is `Ty::Pointed{slice:true}`.
3. **Checks:** build, `lower-std` fixpoint, clippy, fmt, unproved, pre-push, and the filters list, lambda, array, run, walk, code and function. The second `function` run was wasted (same failure, never green). The broad filters list (554 tests) and run (200) overlapped the narrower ones and found nothing.
4. **One change:** `nikaia test --known` should take a name or issue number, and builder.md should say so; until then, say that it moves every known test that passes.
5. **Issue lacked:**
   - `wrong I5`: the `ref Vec` form with one lambda already printed 2 on 47aec6985e; only `ref Array` failed.
   - `knowledge: Lowering | A list literal's lambdas are written as Kept only when a_list_of_code_wanted recognises the declared type, so a new list-like type must be added there.`
6. **Traps:**
   - `Fact: Core | nikaia test --known moves every known-defect test that passes, also other issues' tests; check git status and move those back.`
   - `Fact: Core | nikaia fmt on a whole compiler file can reindent old lines; read its diff and keep only your own hunks.`
   - `Fact: Core | the_functions_of_a_struct_are_asked can fail in a filtered run with "the settings disagree" and pass alone (2026-12-27, tree of cc202bb753; fresh against cached build suspected, not proven).`
7. **Same work area:**
   - `Fact: Lists of code | Key files are check_core_leaves.nika (a_list_as_made, a_list_of_code_wanted, a_list_of_code_handed), check_core_args.nika (check_core_args_list_keeps) and check_types.nika (element_walked, parts_walked).`
   - `Fact: Lists of code | A literal of lambdas for a generic ref Vec[fn(T) -> T sync] still ends in NK1343 (2026-12-27, tree of cc202bb753); suspected, not traced: a_list_of_code_wanted gives null for a type naming a variable.`
