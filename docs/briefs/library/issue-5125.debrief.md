1. Three build cycles took the most time: the first `lower-std` alone was 4m41s and the first build 3m37s. Cycle 2 fixed a `catch` that newly drew NK1134. Cycle 3 took back a false "has no entry called `read`" for entries that take types. `pre-push` with `expectations` ran over 10 minutes.
2. I had to look up where a call's refusal is recorded for the lowering (`dsl_refused`, `check_core_expr_unanswered`), and that rules with types leave `GrammarDef.rules` before the check. ADR-grammar-syntax-v1 D6 was another lookup.
3. I ran the probe matrix, `test --known`, the filters grammar, dsl_block, private, comptime, catch and package, clippy, fmt, the `lower-std` fixpoint and `pre-push`. The first round of filters and clippy was partly wasted: `private` failed and all of it ran again after the rebuild. I also ran clippy one extra time in between.
4. In builder.md: "Before the first build, probe the typed (`rule r[T]`), bracketed, `catch` and private forms of a grammar call on the old binary." I probed brackets, `catch` and private there but not typed rules, which cost the third cycle.
5. Judged by `docs/issues.md`:
   - `broke I7`: the cause was only `suspected`, and the sibling shapes were not traced (a grammar in another file drew NK1171, brackets drew NK1117).
   - `knowledge: Lowering and lower-std | A grammar's rules that take types are removed from GrammarDef.rules before the checker runs, so a rule not found there may still exist.`
6. Traps:
   - `Fact: Lowering and lower-std | A checker path that returns early for a call the lowering refuses must call check_core_expr_unanswered(state), or a catch around it draws NK1134 first.`
   - `Fact: Lowering and lower-std | grammar_types_def takes rules with type parameters out of GrammarDef.rules before the check, so never report a missing rule as nonexistent from that list.`
   - `Fact: Core | pre-push.nika with the expectations step can pass the 600 s foreground limit (1126 tests, 2026-12-25), so run it with run_in_background.`
7. For the next builder in this area:
   - `Fact: Grammar calls | A called rule is resolved in check_core_call_named_call and check_core_call_filled (check_core_call.nika), its refusal words are in check_core_comptime.nika, and emit_call_grammar (emit_core_calls.nika) throws them.`
   - `Fact: Grammar calls | Measure with nikaia test --project tests/compiler --filter grammar: 169 passed on 2026-12-25, commit 0deec889.`
