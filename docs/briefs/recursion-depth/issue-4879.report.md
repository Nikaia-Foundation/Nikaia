Result: partial, the shapes that still stay calls are not yet named in ADR-tail-calls-v1 D3; everything else is committed locally as `b1c6d1a80d`, not pushed
Tests: `tail_call_deep_2` (the shapes 1,000,000 deep, stay-a-call shapes a few deep) and `tail_call_deep_checked` (preconditions) pass at both settings; on the old compiler an earlier version of the first, without the list-literal function, overflowed the stack, and the second's program stopped with NK1343; filters `tail_`, recursion, recursive, deep, drop, cleanup and settle all passed; filter measure matched no test; full suite not run
Gate: green
Deviation: one commit instead of one per item, because the items change the same functions and were only built and tested together; `(#4879)` instead of the closing word, because D3 is open; a second test program was added for preconditions, because they need `unproved-claims = "warn"` in a project of their own
Found: a parameter of views marked `keep` and returned whole fails to compile, `fn kept(keep c: Vec[ref String]) -> Vec[ref String] { return c }` gives `warning[NK1334]: `c` is marked `keep`, but `kept` never keeps it.` and `error[NK1343]: Internal compiler error.`
Found: with `unproved-claims = "warn"`, an unproved precondition on a call of a function with a `comptime` parameter fails, `fn copied(comptime step: i64, n: i64) -> i64 { assert(n >= 0) if n == 0 { return step } return copied(step, n - opaque(n) * step) }` gave `error[NK1343]: Internal compiler error.` with "cannot find value `__nikaia_arg0`" on the old compiler; self calls written as a loop are fine now, an ordinary call is untested
Needs: supervisor decision, may D3 name these as staying a call: a function under a settle point; a function that waits for its own tasks at its end; a local whose type the walk does not know, or a `Seq` or function value made by a call of the program's own; a call in a loop that settles each turn when it hands on something made in that turn that is not a plain number
Changelog: More functions that call themselves as their last step now run as a loop and no longer overflow the stack, among them calls before a bare `return`, calls on another receiver in a generic type, and copies for a `comptime` value.
Issue: complete
Owner: none
Comment: none
Friction: compiler builds of about 10 minutes each, one of them lost to a type error of mine, and a second build whenever the new rule changed the compiler's own lowered files
Pushed: local b1c6d1a80d88c0cfa02ada7ffdfbda716121b95c
Supervisor: 2026-12-27: accepted, ADR-tail-calls-v1 D3 names the shapes that stay a call (8c7c870135, closes the issue); the findings are #5960 and #5961
Commit: More self calls at the end are a loop (#4879)
Files: crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/emit_tail_calls.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered/check_arith.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_boundary.rs crates/nikaia-compiler/src/lowered/check_compare.rs crates/nikaia-compiler/src/lowered/check_copies.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_defaults.rs crates/nikaia-compiler/src/lowered/check_fields.rs crates/nikaia-compiler/src/lowered/check_grammar.rs crates/nikaia-compiler/src/lowered/check_imports.rs crates/nikaia-compiler/src/lowered/check_items.rs crates/nikaia-compiler/src/lowered/check_kinds.rs crates/nikaia-compiler/src/lowered/check_lambdas.rs crates/nikaia-compiler/src/lowered/check_lookups.rs crates/nikaia-compiler/src/lowered/check_named_walk.rs crates/nikaia-compiler/src/lowered/check_notes.rs crates/nikaia-compiler/src/lowered/check_numbers4.rs crates/nikaia-compiler/src/lowered/check_numbers5.rs crates/nikaia-compiler/src/lowered/check_patterns.rs crates/nikaia-compiler/src/lowered/check_reads.rs crates/nikaia-compiler/src/lowered/check_simd.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/check_texts.rs crates/nikaia-compiler/src/lowered/check_values.rs crates/nikaia-compiler/src/lowered/copy_run.rs crates/nikaia-compiler/src/lowered/emit_below.rs crates/nikaia-compiler/src/lowered/emit_core_below.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_leaves.rs crates/nikaia-compiler/src/lowered/emit_core_reads.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_keeps.rs crates/nikaia-compiler/src/lowered/emit_tail_calls.rs crates/nikaia-compiler/src/lowered/emit_types.rs crates/nikaia-compiler/src/lowered/fold_bound.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/lowered/maps.rs crates/nikaia-compiler/src/lowered/measures_walk.rs crates/nikaia-compiler/src/lowered/package_graph.rs crates/nikaia-compiler/src/lowered/prove_terms.rs crates/nikaia-compiler/src/lowered/prover_calls.rs crates/nikaia-compiler/src/lowered/rebuilds.rs crates/nikaia-compiler/src/lowered/recursion.rs crates/nikaia-compiler/src/lowered/recursion_depth.rs crates/nikaia-compiler/src/lowered/sharing.rs crates/nikaia-compiler/src/lowered/tail_adds.rs crates/nikaia-compiler/src/lowered/tail_calls.rs crates/nikaia-compiler/src/lowered/tail_holes.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/recursion_depth.nika crates/nikaia-compiler/src/tail_adds.nika crates/nikaia-compiler/src/tail_calls.nika crates/nikaia-compiler/src/tail_holes.nika tests/compiler/tests/tail_call_deep_2.nika tests/compiler/tests/tail_call_deep_2.stdout tests/compiler/tests/tail_call_deep_checked.nika tests/compiler/tests/tail_call_deep_checked.stdout

> Most of "Tail self calls that stay a call although the rule promises a loop" (#4879) is done and committed locally as `b1c6d1a80d`, not pushed. What remains is naming in D3 the shapes that stay calls, and that is your decision. I therefore wrote `(#4879)`, not the word that closes the issue.
> 
> ## What loops now
> 1. **Bare `return`:** a call that stands before one, also inside a loop or a `match` arm.
> 2. **Arguments from outside the pass:**
>    - a `let mut` local that only ever holds values from outside;
>    - a struct, tuple or list literal of views handed on by value.
> 3. **Receivers and preconditions:**
>    - a changed receiver in a generic type;
>    - `keep self` of a type that is not copied;
>    - a precondition checked together with a changed receiver or a `mut` argument.
> 4. **Tasks and loops:**
>    - functions whose tasks end before the call, or that nobody waits for;
>    - self calls inside a loop that settles each turn, if nothing made in the turn is handed on except plain numbers.
> 5. **Locals:** closures, other names of a function, sequences from `std` steps, and more library types.
> 6. **Copies:** for a `comptime` value and for a type.
> 
> ## How I checked it
> - `tail_call_deep_2.nika` runs these shapes 1,000,000 deep and passes at both settings. The old compiler overflows its stack on it.
> - `tail_call_deep_checked.nika` covers the preconditions and passes too. The old compiler fails on that program with an internal error.
> - Shapes that must stay calls run a few deep in the first test. At 1,000 deep, an earlier version of that program (without the list-literal function) printed the same on both compilers, including the order of `Drop`.
> - The neighbouring tests (recursion, deep, drop, cleanup, settle), clippy, the proof check and `pre-push` are green. I did not run the full suite.
> 
> ## Built otherwise than the issue says
> It is one commit, not one per item. All items change the same few functions, and I only built and tested them together.
> 
> ## Proposal for D3 (needs your decision)
> These still stay calls, and D3 should name them:
> - a function under a settle point, because its cleanups run after the call;
> - a function that waits for its own tasks at its end;
> - a local whose type the walk does not know, or a `Seq` or function value made by a call of the program's own;
> - a call inside a loop that settles each turn, when it hands on something made in that turn that is not a plain number.
> 
> A literal lent to a lent parameter is already covered by D3. A call with another `comptime` value goes to a different copy, so it is not a self call.
> 
> ## Found
> **Found:** returning a parameter that holds views, when it is marked `keep`, is an internal compiler error (NK1343), even without recursion. The output lends the list but has to return a `Vec`. ADR-views-v5 D2 says returning is not keeping, so how to lower it is a decision about views, and I left it.
> ```nika
> fn kept(keep c: Vec[ref String]) -> Vec[ref String] {
>   return c
> }
> ```
> 
> **Found:** an unproved precondition on a call to a function with a `comptime` parameter is an internal compiler error (`__nikaia_arg0` not found) with `unproved-claims = "warn"`. I saw it on the old compiler. Self calls written as a loop are now fine; from reading the code, ordinary calls should still fail, but I did not test one.
> ```nika
> fn copied(comptime step: i64, n: i64) -> i64 {
>   assert(n >= 0)
>   if n == 0 {
>     return step
>   }
>   return copied(step, n - opaque(n) * step)
> }
> ```
